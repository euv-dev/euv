use super::*;

/// Fluent zero-allocation builder methods for `Style`.
impl Style {
    /// Returns a shared reference to the embedded `LayoutStyle` without copying by value.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Style reference.
    ///
    /// # Returns
    ///
    /// - `&LayoutStyle` - Borrowed layout style reference.
    #[must_use]
    #[inline(always)]
    pub fn layout_ref(&self) -> &LayoutStyle {
        let Self { layout, .. } = self;
        layout
    }

    /// Returns a shared reference to the embedded `PaintStyle` without copying by value.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Style reference.
    ///
    /// # Returns
    ///
    /// - `&PaintStyle` - Borrowed paint style reference.
    #[must_use]
    #[inline(always)]
    pub fn paint_ref(&self) -> &PaintStyle {
        let Self { paint, .. } = self;
        paint
    }

    /// Returns a shared reference to the embedded `TextStyle` without copying by value.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Style reference.
    ///
    /// # Returns
    ///
    /// - `&TextStyle` - Borrowed typography style reference.
    #[must_use]
    #[inline(always)]
    pub fn text_ref(&self) -> &TextStyle {
        let Self { text, .. } = self;
        text
    }

    /// Mutates the embedded `LayoutStyle` directly in place without copying `Style` by value.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable style reference.
    /// - `CallbackFn` - In-place mutation closure receiving `&mut LayoutStyle`.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable style reference for chaining.
    #[inline(always)]
    pub fn mutate_layout<CallbackFn>(&mut self, update: CallbackFn) -> &mut Self
    where
        CallbackFn: FnOnce(&mut LayoutStyle),
    {
        update(self.get_mut_layout());
        self
    }

    /// Mutates the embedded `PaintStyle` directly in place without copying `Style` by value.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable style reference.
    /// - `CallbackFn` - In-place mutation closure receiving `&mut PaintStyle`.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable style reference for chaining.
    #[inline(always)]
    pub fn mutate_paint<CallbackFn>(&mut self, update: CallbackFn) -> &mut Self
    where
        CallbackFn: FnOnce(&mut PaintStyle),
    {
        update(self.get_mut_paint());
        self
    }

    /// Mutates the embedded `TextStyle` directly in place without copying `Style` by value.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable style reference.
    /// - `CallbackFn` - In-place mutation closure receiving `&mut TextStyle`.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable style reference for chaining.
    #[inline(always)]
    pub fn mutate_text<CallbackFn>(&mut self, update: CallbackFn) -> &mut Self
    where
        CallbackFn: FnOnce(&mut TextStyle),
    {
        update(self.get_mut_text());
        self
    }

    /// Sets the flex container axis direction directly in place without copying `Style`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable style reference.
    /// - `FlexDirection` - Target flex axis direction.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable style reference for chaining.
    #[inline(always)]
    pub fn set_direction_in_place(&mut self, direction: FlexDirection) -> &mut Self {
        let layout: &mut LayoutStyle = self.get_mut_layout();
        if layout.get_display() != Display::None {
            layout.set_display(Display::Flex);
        }
        layout.set_flex_direction(direction);
        self
    }

    /// Configures a horizontal flex row directly in place without copying `Style`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable style reference.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable style reference for chaining.
    #[inline(always)]
    pub fn set_row_in_place(&mut self) -> &mut Self {
        self.set_direction_in_place(FlexDirection::Row)
    }

    /// Configures a vertical flex column directly in place without copying `Style`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable style reference.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable style reference for chaining.
    #[inline(always)]
    pub fn set_column_in_place(&mut self) -> &mut Self {
        self.set_direction_in_place(FlexDirection::Column)
    }

    /// Configures a grid layout directly in place without copying `Style`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable style reference.
    /// - `u16` - Number of grid columns (clamped to at least 1).
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable style reference for chaining.
    #[inline(always)]
    pub fn set_grid_in_place(&mut self, columns: u16) -> &mut Self {
        let layout: &mut LayoutStyle = self.get_mut_layout();
        if layout.get_display() != Display::None {
            layout.set_display(Display::Grid);
        }
        layout.set_grid_columns(columns.max(1));
        self
    }

    /// Sets uniform row and column gaps directly in place without copying `Style`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable style reference.
    /// - `f32` - Gap in logical pixels.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable style reference for chaining.
    #[inline(always)]
    pub fn set_gap_in_place(&mut self, gap: f32) -> &mut Self {
        let clamped: f32 = gap.max(0.0);
        let layout: &mut LayoutStyle = self.get_mut_layout();
        layout.set_row_gap(clamped);
        layout.set_column_gap(clamped);
        self
    }

    /// Sets solid background fill color directly in place without copying `Style`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable style reference.
    /// - `Color` - Background color.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable style reference for chaining.
    #[inline(always)]
    pub fn set_background_in_place(&mut self, color: Color) -> &mut Self {
        self.get_mut_paint().set_background(Some(color));
        self
    }

    /// Sets border stroke width and color directly in place without copying `Style`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable style reference.
    /// - `f32` - Border width in logical pixels.
    /// - `Color` - Border color.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable style reference for chaining.
    #[inline(always)]
    pub fn set_border_in_place(&mut self, width: f32, color: Color) -> &mut Self {
        self.get_mut_paint()
            .set_border(Border::new(width.max(0.0), color));
        self
    }

    /// Sets uniform corner radius directly in place without copying `Style`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable style reference.
    /// - `f32` - Corner radius in logical pixels.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable style reference for chaining.
    #[inline(always)]
    pub fn set_radius_in_place(&mut self, radius: f32) -> &mut Self {
        self.get_mut_paint()
            .set_radius(CornerRadius::all(radius.max(0.0)));
        self
    }

    /// Sets opacity in `[0.0, 1.0]` directly in place without copying `Style`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable style reference.
    /// - `f32` - Opacity factor.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable style reference for chaining.
    #[inline(always)]
    pub fn set_opacity_in_place(&mut self, opacity: f32) -> &mut Self {
        self.get_mut_paint().set_opacity(opacity.clamp(0.0, 1.0));
        self
    }

    /// Sets foreground text color directly in place without copying `Style`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable style reference.
    /// - `Color` - Text color.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable style reference for chaining.
    #[inline(always)]
    pub fn set_color_in_place(&mut self, color: Color) -> &mut Self {
        self.get_mut_text().set_color(color);
        self
    }

    /// Sets font size in logical pixels directly in place without copying `Style`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable style reference.
    /// - `f32` - Font size in pixels.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable style reference for chaining.
    #[inline(always)]
    pub fn set_font_size_in_place(&mut self, size: f32) -> &mut Self {
        self.get_mut_text().set_font_size(size.max(6.0));
        self
    }

    /// Applies any strongly-typed `StyleApply` value (e.g. `AlignItems::Center`, `Overflow::Hidden`, `Shadow`) to this style.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `ValueType` - Typed property implementing `StyleApply`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn apply<ValueType>(self, prop: ValueType) -> Self
    where
        ValueType: StyleApply,
    {
        prop.apply_to(self)
    }

    /// Sets the flex container axis direction (`FlexDirection::Row` or `FlexDirection::Column`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `FlexDirection` - Target flex axis direction.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn direction(mut self, direction: FlexDirection) -> Self {
        let _: &mut Self = self.set_direction_in_place(direction);
        self
    }

    /// Sets the box display mode.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `Display` - Target display mode.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn display(mut self, display: Display) -> Self {
        self.get_mut_layout().set_display(display);
        self
    }

    /// Sets the positioning mode.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `Position` - Target position mode.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn position(mut self, position: Position) -> Self {
        self.get_mut_layout().set_position(position);
        self
    }

    /// Configures a horizontal flex row.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn row(mut self) -> Self {
        let _: &mut Self = self.set_row_in_place();
        self
    }

    /// Configures a vertical flex column.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn column(mut self) -> Self {
        let _: &mut Self = self.set_column_in_place();
        self
    }

    /// Configures a grid layout with `columns` equal-width columns.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `u16` - Number of grid columns (clamped to at least 1).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn grid(mut self, columns: u16) -> Self {
        let _: &mut Self = self.set_grid_in_place(columns);
        self
    }

    /// Sets flex wrapping behavior.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `FlexWrap` - Wrap mode.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn wrap(mut self, wrap: FlexWrap) -> Self {
        self.get_mut_layout().set_flex_wrap(wrap);
        self
    }

    /// Sets main-axis justification.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `JustifyContent` - Justification mode.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn justify(mut self, justify: JustifyContent) -> Self {
        self.get_mut_layout().set_justify_content(justify);
        self
    }

    /// Sets cross-axis alignment.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `AlignItems` - Cross-axis alignment.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn align(mut self, align: AlignItems) -> Self {
        self.get_mut_layout().set_align_items(align);
        self
    }

    /// Sets flex grow factor.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `f32` - Flex grow factor.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn flex_grow(mut self, grow: f32) -> Self {
        self.get_mut_layout().set_flex_grow(grow.max(0.0));
        self
    }

    /// Sets flex shrink factor.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `f32` - Flex shrink factor.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn flex_shrink(mut self, shrink: f32) -> Self {
        self.get_mut_layout().set_flex_shrink(shrink.max(0.0));
        self
    }

    /// Sets width length.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `Length` - Target width.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn width(mut self, width: Length) -> Self {
        self.get_mut_layout().set_width(width);
        self
    }

    /// Sets height length.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `Length` - Target height.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn height(mut self, height: Length) -> Self {
        self.get_mut_layout().set_height(height);
        self
    }

    /// Sets minimum width constraint.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `Length` - Minimum width.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn min_width(mut self, min_width: Length) -> Self {
        self.get_mut_layout().set_min_width(min_width);
        self
    }

    /// Sets minimum height constraint.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `Length` - Minimum height.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn min_height(mut self, min_height: Length) -> Self {
        self.get_mut_layout().set_min_height(min_height);
        self
    }

    /// Sets maximum width constraint.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `Length` - Maximum width.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn max_width(mut self, max_width: Length) -> Self {
        self.get_mut_layout().set_max_width(max_width);
        self
    }

    /// Sets maximum height constraint.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `Length` - Maximum height.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn max_height(mut self, max_height: Length) -> Self {
        self.get_mut_layout().set_max_height(max_height);
        self
    }

    /// Sets an explicit width-to-height aspect ratio constraint.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `f32` - Positive aspect ratio (`width / height`).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn aspect_ratio(mut self, ratio: f32) -> Self {
        if ratio > 0.0 && ratio.is_finite() {
            self.get_mut_layout().set_aspect_ratio(Some(ratio));
        }
        self
    }

    /// Sets uniform gap along both row and column axes.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `f32` - Gap in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn gap(mut self, gap: f32) -> Self {
        let _: &mut Self = self.set_gap_in_place(gap);
        self
    }

    /// Sets inner padding edges.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `Edges` - Inner padding insets.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn padding(mut self, padding: Edges) -> Self {
        self.get_mut_layout().set_padding(padding);
        self
    }

    /// Sets outer margin edges.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `Edges` - Outer margin insets.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn margin(mut self, margin: Edges) -> Self {
        self.get_mut_layout().set_margin(margin);
        self
    }

    /// Sets overflow behavior.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `Overflow` - Target overflow behavior.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn overflow(mut self, overflow: Overflow) -> Self {
        self.get_mut_layout().set_overflow(overflow);
        self
    }

    /// Sets stacking z-index.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `i32` - Stacking layer index.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn z_index(mut self, z_index: i32) -> Self {
        self.get_mut_layout().set_z_index(z_index);
        self
    }

    /// Sets absolute or fixed inset coordinates.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `Option<f32>` - Top offset.
    /// - `Option<f32>` - Right offset.
    /// - `Option<f32>` - Bottom offset.
    /// - `Option<f32>` - Left offset.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn inset(
        mut self,
        top: Option<f32>,
        right: Option<f32>,
        bottom: Option<f32>,
        left: Option<f32>,
    ) -> Self {
        self.get_mut_layout().set_top(top);
        self.get_mut_layout().set_right(right);
        self.get_mut_layout().set_bottom(bottom);
        self.get_mut_layout().set_left(left);
        self
    }

    /// Sets solid background fill color.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `Color` - Background color.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn background(mut self, color: Color) -> Self {
        let _: &mut Self = self.set_background_in_place(color);
        self
    }

    /// Sets linear gradient fill.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `LinearGradient` - Linear gradient specification.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn gradient(mut self, gradient: LinearGradient) -> Self {
        self.get_mut_paint().set_gradient(Some(gradient));
        self
    }

    /// Sets border stroke width and color.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `f32` - Border width in logical pixels.
    /// - `Color` - Border color.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn border(mut self, width: f32, color: Color) -> Self {
        let _: &mut Self = self.set_border_in_place(width, color);
        self
    }

    /// Sets uniform corner radius.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `f32` - Corner radius in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn radius(mut self, radius: f32) -> Self {
        let _: &mut Self = self.set_radius_in_place(radius);
        self
    }

    /// Sets drop shadow.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `Shadow` - Shadow definition.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn shadow(mut self, shadow: Shadow) -> Self {
        self.get_mut_paint().set_shadow(Some(shadow));
        self
    }

    /// Sets focus ring stroke.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `Border` - Focus ring width and color.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn focus_ring(mut self, ring: Border) -> Self {
        self.get_mut_paint().set_focus_ring(Some(ring));
        self
    }

    /// Sets opacity in `[0.0, 1.0]`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `f32` - Opacity factor.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn opacity(mut self, opacity: f32) -> Self {
        let _: &mut Self = self.set_opacity_in_place(opacity);
        self
    }

    /// Sets cursor icon hint.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `CursorIcon` - Target cursor icon.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn cursor(mut self, cursor: CursorIcon) -> Self {
        self.get_mut_paint().set_cursor(cursor);
        self
    }

    /// Sets pointer hit-test participation behavior.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `PointerEvents` - Target pointer-events mode.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn pointer_events(mut self, pointer_events: PointerEvents) -> Self {
        self.get_mut_paint().set_pointer_events(pointer_events);
        self
    }

    /// Sets foreground text color.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `Color` - Text color.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn color(mut self, color: Color) -> Self {
        let _: &mut Self = self.set_color_in_place(color);
        self
    }

    /// Sets font size in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `f32` - Font size in pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn font_size(mut self, size: f32) -> Self {
        let _: &mut Self = self.set_font_size_in_place(size);
        self
    }

    /// Sets font weight.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `FontWeight` - Target font weight.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn font_weight(mut self, weight: FontWeight) -> Self {
        self.get_mut_text().set_weight(weight);
        self
    }

    /// Sets font family.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `FontFamily` - Semantic font family.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn font_family(mut self, family: FontFamily) -> Self {
        self.get_mut_text().set_family(family);
        self
    }

    /// Sets italic font slant.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `bool` - Whether italic slant is active.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn italic(mut self, italic: bool) -> Self {
        self.get_mut_text().set_italic(italic);
        self
    }

    /// Sets horizontal text alignment.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `TextAlign` - Text alignment.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn text_align(mut self, align: TextAlign) -> Self {
        self.get_mut_text().set_align(align);
        self
    }

    /// Sets text overflow behavior.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `TextOverflow` - Overflow strategy.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn text_overflow(mut self, overflow: TextOverflow) -> Self {
        self.get_mut_text().set_overflow(overflow);
        self
    }

    /// Configures interactive text selection and copy mode on this node and its descendant text subtree.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `TextSelectMode` - Selection mode (`None` disables and opts out, `SelectAndCopy` enables drag selection, `All` selects full block on click).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn text_select(mut self, mode: TextSelectMode) -> Self {
        self.get_mut_text().set_text_select(Some(mode));
        self
    }

    /// Enables or disables native text selection on this node and its descendant text subtree.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `bool` - Whether native text selection is enabled (`true`) or explicitly disabled (`false`).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn selectable(self, selectable: bool) -> Self {
        let mode: TextSelectMode = if selectable {
            TextSelectMode::SelectAndCopy
        } else {
            TextSelectMode::None
        };
        self.text_select(mode)
    }

    /// Sets the translucent highlight fill color used when rendering selected text ranges.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `Color` - Selection highlight color.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn selection_color(mut self, color: Color) -> Self {
        self.get_mut_text().set_selection_color(Some(color));
        self
    }

    /// Configures whether scroll deltas stop at this node (`true`) or chain/penetrate to parent scrollables (`false`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `bool` - `true` blocks scroll penetration to ancestors; `false` permits scroll chaining.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn stop_scroll_propagation(mut self, stop: bool) -> Self {
        self.get_mut_paint().set_stop_scroll_propagation(stop);
        self
    }

    /// Configures whether click/pointer events stop bubbling at this node (`true`) or bubble to ancestors (`false`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `bool` - `true` blocks event bubbling; `false` permits bubbling.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn stop_event_propagation(mut self, stop: bool) -> Self {
        self.get_mut_paint().set_stop_event_propagation(stop);
        self
    }

    /// Merges all non-default layout, paint, and text properties from `overrides` onto `self`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Base component or element style.
    /// - `&Self` - Override style whose non-default fields replace base fields.
    ///
    /// # Returns
    ///
    /// - `Self` - Combined style with overrides applied.
    #[must_use]
    pub fn merge_overrides(mut self, overrides: &Self) -> Self {
        let def: Self = Self::default();
        let ol: LayoutStyle = overrides.get_layout();
        let layout_style: LayoutStyle = def.get_layout();
        let ml: &mut LayoutStyle = self.get_mut_layout();
        if ol.get_display() != layout_style.get_display() {
            let _: &mut LayoutStyle = ml.set_display(ol.get_display());
        }
        if ol.get_position() != layout_style.get_position() {
            let _: &mut LayoutStyle = ml.set_position(ol.get_position());
        }
        if ol.get_flex_direction() != layout_style.get_flex_direction() {
            let _: &mut LayoutStyle = ml.set_flex_direction(ol.get_flex_direction());
        }
        if ol.get_flex_wrap() != layout_style.get_flex_wrap() {
            let _: &mut LayoutStyle = ml.set_flex_wrap(ol.get_flex_wrap());
        }
        if ol.get_justify_content() != layout_style.get_justify_content() {
            let _: &mut LayoutStyle = ml.set_justify_content(ol.get_justify_content());
        }
        if ol.get_align_items() != layout_style.get_align_items() {
            let _: &mut LayoutStyle = ml.set_align_items(ol.get_align_items());
        }
        if ol.get_align_self() != layout_style.get_align_self() {
            let _: &mut LayoutStyle = ml.set_align_self(ol.get_align_self());
        }
        if ol.get_overflow() != layout_style.get_overflow() {
            let _: &mut LayoutStyle = ml.set_overflow(ol.get_overflow());
        }
        if ol.get_flex_basis() != layout_style.get_flex_basis() {
            let _: &mut LayoutStyle = ml.set_flex_basis(ol.get_flex_basis());
        }
        if ol.get_width() != layout_style.get_width() {
            let _: &mut LayoutStyle = ml.set_width(ol.get_width());
        }
        if ol.get_height() != layout_style.get_height() {
            let _: &mut LayoutStyle = ml.set_height(ol.get_height());
        }
        if ol.get_min_width() != layout_style.get_min_width() {
            let _: &mut LayoutStyle = ml.set_min_width(ol.get_min_width());
        }
        if ol.get_min_height() != layout_style.get_min_height() {
            let _: &mut LayoutStyle = ml.set_min_height(ol.get_min_height());
        }
        if ol.get_max_width() != layout_style.get_max_width() {
            let _: &mut LayoutStyle = ml.set_max_width(ol.get_max_width());
        }
        if ol.get_max_height() != layout_style.get_max_height() {
            let _: &mut LayoutStyle = ml.set_max_height(ol.get_max_height());
        }
        if ol.get_flex_grow() != layout_style.get_flex_grow() {
            let _: &mut LayoutStyle = ml.set_flex_grow(ol.get_flex_grow());
        }
        if ol.get_flex_shrink() != layout_style.get_flex_shrink() {
            let _: &mut LayoutStyle = ml.set_flex_shrink(ol.get_flex_shrink());
        }
        if ol.get_margin() != layout_style.get_margin() {
            let _: &mut LayoutStyle = ml.set_margin(ol.get_margin());
        }
        if ol.get_padding() != layout_style.get_padding() {
            let _: &mut LayoutStyle = ml.set_padding(ol.get_padding());
        }
        if ol.get_row_gap() != layout_style.get_row_gap() {
            let _: &mut LayoutStyle = ml.set_row_gap(ol.get_row_gap());
        }
        if ol.get_column_gap() != layout_style.get_column_gap() {
            let _: &mut LayoutStyle = ml.set_column_gap(ol.get_column_gap());
        }
        if let Some(top) = ol.top_offset() {
            let _: &mut LayoutStyle = ml.set_top(Some(top));
        }
        if let Some(right) = ol.right_offset() {
            let _: &mut LayoutStyle = ml.set_right(Some(right));
        }
        if let Some(bottom) = ol.bottom_offset() {
            let _: &mut LayoutStyle = ml.set_bottom(Some(bottom));
        }
        if let Some(left) = ol.left_offset() {
            let _: &mut LayoutStyle = ml.set_left(Some(left));
        }
        if let Some(ratio) = ol.aspect_ratio_value() {
            let _: &mut LayoutStyle = ml.set_aspect_ratio(Some(ratio));
        }
        if ol.get_z_index() != layout_style.get_z_index() {
            let _: &mut LayoutStyle = ml.set_z_index(ol.get_z_index());
        }
        if ol.get_grid_columns() != layout_style.get_grid_columns() {
            let _: &mut LayoutStyle = ml.set_grid_columns(ol.get_grid_columns());
        }
        let op: PaintStyle = overrides.get_paint();
        let dp: PaintStyle = def.get_paint();
        let mp: &mut PaintStyle = self.get_mut_paint();
        if let Some(bg) = op.background_color() {
            let _: &mut PaintStyle = mp.set_background(Some(bg));
        }
        if let Some(grad) = op.background_gradient() {
            let _: &mut PaintStyle = mp.set_gradient(Some(grad));
        }
        if op.get_border() != dp.get_border() {
            let _: &mut PaintStyle = mp.set_border(op.get_border());
        }
        if op.get_radius() != dp.get_radius() {
            let _: &mut PaintStyle = mp.set_radius(op.get_radius());
        }
        if let Some(shadow) = op.box_shadow() {
            let _: &mut PaintStyle = mp.set_shadow(Some(shadow));
        }
        if let Some(ring) = op.focus_ring_border() {
            let _: &mut PaintStyle = mp.set_focus_ring(Some(ring));
        }
        if op.get_opacity() != dp.get_opacity() {
            let _: &mut PaintStyle = mp.set_opacity(op.get_opacity());
        }
        if op.get_transform() != dp.get_transform() {
            let _: &mut PaintStyle = mp.set_transform(op.get_transform());
        }
        if op.get_cursor() != dp.get_cursor() {
            let _: &mut PaintStyle = mp.set_cursor(op.get_cursor());
        }
        if op.get_pointer_events() != dp.get_pointer_events() {
            let _: &mut PaintStyle = mp.set_pointer_events(op.get_pointer_events());
        }
        if op.get_stop_scroll_propagation() != dp.get_stop_scroll_propagation() {
            let _: &mut PaintStyle =
                mp.set_stop_scroll_propagation(op.get_stop_scroll_propagation());
        }
        if op.get_stop_event_propagation() != dp.get_stop_event_propagation() {
            let _: &mut PaintStyle = mp.set_stop_event_propagation(op.get_stop_event_propagation());
        }
        let ot: TextStyle = overrides.get_text();
        let dt: TextStyle = def.get_text();
        let mt: &mut TextStyle = self.get_mut_text();
        if ot.get_family() != dt.get_family() {
            let _: &mut TextStyle = mt.set_family(ot.get_family());
        }
        if ot.get_font_size() != dt.get_font_size() {
            let _: &mut TextStyle = mt.set_font_size(ot.get_font_size());
        }
        if ot.get_weight() != dt.get_weight() {
            let _: &mut TextStyle = mt.set_weight(ot.get_weight());
        }
        if ot.get_line_height() != dt.get_line_height() {
            let _: &mut TextStyle = mt.set_line_height(ot.get_line_height());
        }
        if ot.get_letter_spacing() != dt.get_letter_spacing() {
            let _: &mut TextStyle = mt.set_letter_spacing(ot.get_letter_spacing());
        }
        if ot.get_align() != dt.get_align() {
            let _: &mut TextStyle = mt.set_align(ot.get_align());
        }
        if ot.get_overflow() != dt.get_overflow() {
            let _: &mut TextStyle = mt.set_overflow(ot.get_overflow());
        }
        if ot.get_color() != dt.get_color() {
            let _: &mut TextStyle = mt.set_color(ot.get_color());
        }
        if ot.get_italic() != dt.get_italic() {
            let _: &mut TextStyle = mt.set_italic(ot.get_italic());
        }
        if ot.get_underline() != dt.get_underline() {
            let _: &mut TextStyle = mt.set_underline(ot.get_underline());
        }
        if ot.get_strikethrough() != dt.get_strikethrough() {
            let _: &mut TextStyle = mt.set_strikethrough(ot.get_strikethrough());
        }
        if let Some(mode) = ot.text_select_mode() {
            let _: &mut TextStyle = mt.set_text_select(Some(mode));
        }
        if let Some(sel_color) = ot.selection_color() {
            let _: &mut TextStyle = mt.set_selection_color(Some(sel_color));
        }
        self
    }

    /// Applies an optional override `Style` on top of `self` when present.
    ///
    /// # Arguments
    ///
    /// - `Self` - Base style.
    /// - `Option<Self>` - Optional override style.
    ///
    /// # Returns
    ///
    /// - `Self` - Combined style if `overrides` is `Some`, otherwise `self`.
    #[must_use]
    #[inline(always)]
    pub fn with_overrides(self, overrides: Option<Self>) -> Self {
        match overrides {
            Some(extra) => self.merge_overrides(&extra),
            None => self,
        }
    }
}

/// Resolution helpers for `ResponsiveStyle`.
impl ResponsiveStyle {
    /// Resolves the active `Style` for the supplied `Breakpoint`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Responsive style definition.
    /// - `Breakpoint` - Current viewport breakpoint.
    ///
    /// # Returns
    ///
    /// - `Style` - Resolved concrete style.
    #[must_use]
    #[inline(always)]
    pub fn resolve(&self, breakpoint: Breakpoint) -> Style {
        let Self {
            base,
            compact,
            medium,
        } = *self;
        match breakpoint {
            Breakpoint::Compact => compact.unwrap_or(base),
            Breakpoint::Medium => medium.unwrap_or(base),
            Breakpoint::Expanded => base,
        }
    }
}

/// `StyleApply` implementation for `Display`.
impl StyleApply for Display {
    /// Applies `Display` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Target display mode.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut LayoutStyle = style.get_mut_layout().set_display(self);
    }
}

/// `StyleApply` implementation for `Position`.
impl StyleApply for Position {
    /// Applies `Position` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Target positioning mode.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut LayoutStyle = style.get_mut_layout().set_position(self);
    }
}

/// `StyleApply` implementation for `FlexDirection`.
impl StyleApply for FlexDirection {
    /// Applies `FlexDirection` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Target flex axis direction.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut Style = style.set_direction_in_place(self);
    }
}

/// `StyleApply` implementation for `FlexWrap`.
impl StyleApply for FlexWrap {
    /// Applies `FlexWrap` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Target flex wrap mode.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut LayoutStyle = style.get_mut_layout().set_flex_wrap(self);
    }
}

/// `StyleApply` implementation for `JustifyContent`.
impl StyleApply for JustifyContent {
    /// Applies `JustifyContent` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Target main-axis justification.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut LayoutStyle = style.get_mut_layout().set_justify_content(self);
    }
}

/// `StyleApply` implementation for `AlignItems`.
impl StyleApply for AlignItems {
    /// Applies `AlignItems` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Target cross-axis alignment.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut LayoutStyle = style.get_mut_layout().set_align_items(self);
    }
}

/// `StyleApply` implementation for `AlignSelf`.
impl StyleApply for AlignSelf {
    /// Applies `AlignSelf` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Target self alignment override.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut LayoutStyle = style.get_mut_layout().set_align_self(self);
    }
}

/// `StyleApply` implementation for `Overflow`.
impl StyleApply for Overflow {
    /// Applies `Overflow` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Target overflow behavior.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut LayoutStyle = style.get_mut_layout().set_overflow(self);
    }
}

/// `StyleApply` implementation for `CursorIcon`.
impl StyleApply for CursorIcon {
    /// Applies `CursorIcon` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Target cursor hint.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut PaintStyle = style.get_mut_paint().set_cursor(self);
    }
}

/// `StyleApply` implementation for `PointerEvents`.
impl StyleApply for PointerEvents {
    /// Applies `PointerEvents` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Target pointer-events mode.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut PaintStyle = style.get_mut_paint().set_pointer_events(self);
    }
}

/// `StyleApply` implementation for `FontWeight`.
impl StyleApply for FontWeight {
    /// Applies `FontWeight` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Target font weight.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut TextStyle = style.get_mut_text().set_weight(self);
    }
}

/// `StyleApply` implementation for `FontFamily`.
impl StyleApply for FontFamily {
    /// Applies `FontFamily` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Target font family.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut TextStyle = style.get_mut_text().set_family(self);
    }
}

/// `StyleApply` implementation for `TextAlign`.
impl StyleApply for TextAlign {
    /// Applies `TextAlign` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Target horizontal text alignment.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut TextStyle = style.get_mut_text().set_align(self);
    }
}

/// `StyleApply` implementation for `TextOverflow`.
impl StyleApply for TextOverflow {
    /// Applies `TextOverflow` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Target text overflow strategy.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut TextStyle = style.get_mut_text().set_overflow(self);
    }
}

/// `StyleApply` implementation for `TextSelectMode`.
impl StyleApply for TextSelectMode {
    /// Applies `TextSelectMode` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Target text selection mode.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut TextStyle = style.get_mut_text().set_text_select(Some(self));
    }
}

/// `StyleApply` implementation for `Border`.
impl StyleApply for Border {
    /// Applies `Border` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Stroke width and color.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut PaintStyle = style.get_mut_paint().set_border(self);
    }
}

/// `StyleApply` implementation for `Shadow`.
impl StyleApply for Shadow {
    /// Applies `Shadow` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Drop shadow specification.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut PaintStyle = style.get_mut_paint().set_shadow(Some(self));
    }
}

/// `StyleApply` implementation for `LinearGradient`.
impl StyleApply for LinearGradient {
    /// Applies `LinearGradient` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Linear gradient fill.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut PaintStyle = style.get_mut_paint().set_gradient(Some(self));
    }
}

/// `StyleApply` implementation for `CornerRadius`.
impl StyleApply for CornerRadius {
    /// Applies `CornerRadius` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Corner radius specification.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut PaintStyle = style.get_mut_paint().set_radius(self);
    }
}

/// `StyleApply` implementation for `Transform2D`.
impl StyleApply for Transform2D {
    /// Applies `Transform2D` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - 2D affine transform.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut PaintStyle = style.get_mut_paint().set_transform(self);
    }
}

/// `StyleApply` implementation for `Style` allowing base-style presets inside `style!` blocks.
impl StyleApply for Style {
    /// Replaces `style` in place with `self` as a base preset inside `style!`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Base style preset.
    /// - `&mut Style` - Style accumulator overwritten in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        *style = self;
    }

    /// Returns `self` directly as the initial `Style` without allocating or zeroing `Style::default()`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Base style preset.
    ///
    /// # Returns
    ///
    /// - `Style` - Unmodified base style.
    #[inline(always)]
    fn into_base_style(self) -> Style {
        self
    }
}

/// `StyleApply` implementation for `Option<Style>` merging optional component style overrides inside `style!`.
impl StyleApply for Option<Style> {
    /// Merges `Some(overrides)` onto `style` in place when present.
    ///
    /// # Arguments
    ///
    /// - `Self` - Optional override style.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        if let Some(extra) = self {
            *style = (*style).merge_overrides(&extra);
        }
    }
}

/// `StyleApply` implementation for `Width`.
impl StyleApply for Width {
    /// Applies `Width` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Target width wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut LayoutStyle = style.get_mut_layout().set_width(self.0);
    }
}

/// `StyleApply` implementation for `Height`.
impl StyleApply for Height {
    /// Applies `Height` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Target height wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut LayoutStyle = style.get_mut_layout().set_height(self.0);
    }
}

/// `StyleApply` implementation for `MinWidth`.
impl StyleApply for MinWidth {
    /// Applies `MinWidth` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Minimum width wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut LayoutStyle = style.get_mut_layout().set_min_width(self.0);
    }
}

/// `StyleApply` implementation for `MinHeight`.
impl StyleApply for MinHeight {
    /// Applies `MinHeight` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Minimum height wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut LayoutStyle = style.get_mut_layout().set_min_height(self.0);
    }
}

/// `StyleApply` implementation for `MaxWidth`.
impl StyleApply for MaxWidth {
    /// Applies `MaxWidth` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Maximum width wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut LayoutStyle = style.get_mut_layout().set_max_width(self.0);
    }
}

/// `StyleApply` implementation for `MaxHeight`.
impl StyleApply for MaxHeight {
    /// Applies `MaxHeight` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Maximum height wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut LayoutStyle = style.get_mut_layout().set_max_height(self.0);
    }
}

/// `StyleApply` implementation for `FlexBasis`.
impl StyleApply for FlexBasis {
    /// Applies `FlexBasis` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Flex basis length wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut LayoutStyle = style.get_mut_layout().set_flex_basis(self.0);
    }
}

/// `StyleApply` implementation for `AspectRatio`.
impl StyleApply for AspectRatio {
    /// Applies `AspectRatio` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Positive aspect ratio wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        if self.0 > 0.0 && self.0.is_finite() {
            let _: &mut LayoutStyle = style.get_mut_layout().set_aspect_ratio(Some(self.0));
        }
    }
}

/// `StyleApply` implementation for `Padding`.
impl StyleApply for Padding {
    /// Applies `Padding` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Inner padding wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut LayoutStyle = style.get_mut_layout().set_padding(self.0);
    }
}

/// `StyleApply` implementation for `Margin`.
impl StyleApply for Margin {
    /// Applies `Margin` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Outer margin wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut LayoutStyle = style.get_mut_layout().set_margin(self.0);
    }
}

/// `StyleApply` implementation for `Gap`.
impl StyleApply for Gap {
    /// Applies uniform `Gap` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Uniform gap wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut Style = style.set_gap_in_place(self.0);
    }
}

/// `StyleApply` implementation for `RowGap`.
impl StyleApply for RowGap {
    /// Applies `RowGap` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Vertical row gap wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut LayoutStyle = style.get_mut_layout().set_row_gap(self.0.max(0.0));
    }
}

/// `StyleApply` implementation for `ColumnGap`.
impl StyleApply for ColumnGap {
    /// Applies `ColumnGap` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Horizontal column gap wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut LayoutStyle = style.get_mut_layout().set_column_gap(self.0.max(0.0));
    }
}

/// `StyleApply` implementation for `FlexGrow`.
impl StyleApply for FlexGrow {
    /// Applies `FlexGrow` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Flex grow factor wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut LayoutStyle = style.get_mut_layout().set_flex_grow(self.0.max(0.0));
    }
}

/// `StyleApply` implementation for `FlexShrink`.
impl StyleApply for FlexShrink {
    /// Applies `FlexShrink` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Flex shrink factor wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut LayoutStyle = style.get_mut_layout().set_flex_shrink(self.0.max(0.0));
    }
}

/// `StyleApply` implementation for `ZIndex`.
impl StyleApply for ZIndex {
    /// Applies `ZIndex` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Stacking order wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut LayoutStyle = style.get_mut_layout().set_z_index(self.0);
    }
}

/// `StyleApply` implementation for `GridColumns`.
impl StyleApply for GridColumns {
    /// Applies `GridColumns` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Grid column count wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut Style = style.set_grid_in_place(self.0);
    }
}

/// `StyleApply` implementation for `Inset`.
impl StyleApply for Inset {
    /// Applies `Inset(top, right, bottom, left)` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Four-edge inset wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut LayoutStyle = style
            .get_mut_layout()
            .set_top(self.0)
            .set_right(self.1)
            .set_bottom(self.2)
            .set_left(self.3);
    }
}

/// `StyleApply` implementation for `Background`.
impl StyleApply for Background {
    /// Applies `Background` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Solid background fill color wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut Style = style.set_background_in_place(self.0);
    }
}

/// `StyleApply` implementation for `Radius`.
impl StyleApply for Radius {
    /// Applies uniform `Radius` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Uniform corner radius wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut Style = style.set_radius_in_place(self.0);
    }
}

/// `StyleApply` implementation for `FocusRing`.
impl StyleApply for FocusRing {
    /// Applies `FocusRing` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Focus ring border wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut PaintStyle = style.get_mut_paint().set_focus_ring(Some(self.0));
    }
}

/// `StyleApply` implementation for `Opacity`.
impl StyleApply for Opacity {
    /// Applies `Opacity` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Opacity factor wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut Style = style.set_opacity_in_place(self.0);
    }
}

/// `StyleApply` implementation for `StopScrollPropagation`.
impl StyleApply for StopScrollPropagation {
    /// Applies `StopScrollPropagation` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Scroll propagation blocking wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut PaintStyle = style.get_mut_paint().set_stop_scroll_propagation(self.0);
    }
}

/// `StyleApply` implementation for `StopEventPropagation`.
impl StyleApply for StopEventPropagation {
    /// Applies `StopEventPropagation` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Event propagation blocking wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut PaintStyle = style.get_mut_paint().set_stop_event_propagation(self.0);
    }
}

/// `StyleApply` implementation for `TextColor`.
impl StyleApply for TextColor {
    /// Applies `TextColor` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Foreground text color wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut Style = style.set_color_in_place(self.0);
    }
}

/// `StyleApply` implementation for `FontSize`.
impl StyleApply for FontSize {
    /// Applies `FontSize` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Font size wrapper in logical pixels.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut Style = style.set_font_size_in_place(self.0);
    }
}

/// `StyleApply` implementation for `LineHeight`.
impl StyleApply for LineHeight {
    /// Applies `LineHeight` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Line-height multiplier wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut TextStyle = style.get_mut_text().set_line_height(self.0.max(0.5));
    }
}

/// `StyleApply` implementation for `LetterSpacing`.
impl StyleApply for LetterSpacing {
    /// Applies `LetterSpacing` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Inter-glyph letter spacing wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut TextStyle = style.get_mut_text().set_letter_spacing(self.0);
    }
}

/// `StyleApply` implementation for `Italic`.
impl StyleApply for Italic {
    /// Applies `Italic` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Italic slant wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut TextStyle = style.get_mut_text().set_italic(self.0);
    }
}

/// `StyleApply` implementation for `Underline`.
impl StyleApply for Underline {
    /// Applies `Underline` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Underline decoration wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut TextStyle = style.get_mut_text().set_underline(self.0);
    }
}

/// `StyleApply` implementation for `Strikethrough`.
impl StyleApply for Strikethrough {
    /// Applies `Strikethrough` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Strikethrough decoration wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut TextStyle = style.get_mut_text().set_strikethrough(self.0);
    }
}

/// `StyleApply` implementation for `Selectable`.
impl StyleApply for Selectable {
    /// Applies `Selectable` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Interactive text selection boolean wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let mode: TextSelectMode = if self.0 {
            TextSelectMode::SelectAndCopy
        } else {
            TextSelectMode::None
        };
        let _: &mut TextStyle = style.get_mut_text().set_text_select(Some(mode));
    }
}

/// `StyleApply` implementation for `SelectionColor`.
impl StyleApply for SelectionColor {
    /// Applies `SelectionColor` directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Text selection tint color wrapper.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        let _: &mut TextStyle = style.get_mut_text().set_selection_color(Some(self.0));
    }
}
