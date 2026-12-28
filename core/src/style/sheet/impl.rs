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
    pub(crate) fn set_direction_in_place(&mut self, direction: FlexDirection) -> &mut Self {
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
    pub(crate) fn set_row_in_place(&mut self) -> &mut Self {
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
    pub(crate) fn set_column_in_place(&mut self) -> &mut Self {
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
    pub(crate) fn set_grid_in_place(&mut self, columns: u16) -> &mut Self {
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
    pub(crate) fn set_gap_in_place(&mut self, gap: f32) -> &mut Self {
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
    pub(crate) fn set_background_in_place(&mut self, color: Color) -> &mut Self {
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
    pub(crate) fn set_border_in_place(&mut self, width: f32, color: Color) -> &mut Self {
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
    pub(crate) fn set_radius_in_place(&mut self, radius: f32) -> &mut Self {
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
    pub(crate) fn set_opacity_in_place(&mut self, opacity: f32) -> &mut Self {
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
    pub(crate) fn set_color_in_place(&mut self, color: Color) -> &mut Self {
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
    pub(crate) fn set_font_size_in_place(&mut self, size: f32) -> &mut Self {
        self.get_mut_text().set_font_size(size.max(6.0));
        self
    }

    /// Applies any strongly-typed `StyleApply` value (e.g. `Flex::Direction(FlexDirection::Column)`, `Layout::Overflow(Overflow::Hidden)`, `Paint::Shadow(shadow)`) to this style.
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

    /// Configures whether automatic hover and press background tinting in `PaintPass` is disabled (`true`) or allowed (`false`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `bool` - `true` disables automatic hover/press background tinting; `false` keeps default tinting.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    pub fn disable_auto_interactive_tint(mut self, disabled: bool) -> Self {
        let _: &mut PaintStyle = self
            .get_mut_paint()
            .set_disable_auto_interactive_tint(disabled);
        self
    }

    /// Sets per-item cross-axis alignment override (`AlignSelf`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `AlignSelf` - Per-item cross-axis alignment override.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn align_self(mut self, align_self: AlignSelf) -> Self {
        let _: &mut LayoutStyle = self.get_mut_layout().set_align_self(align_self);
        self
    }

    /// Sets initial flex main-axis basis length.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `Length` - Flex basis length.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn flex_basis(mut self, basis: Length) -> Self {
        let _: &mut LayoutStyle = self.get_mut_layout().set_flex_basis(basis);
        self
    }

    /// Sets vertical row gap in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `f32` - Row gap in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn row_gap(mut self, gap: f32) -> Self {
        let _: &mut LayoutStyle = self.get_mut_layout().set_row_gap(gap.max(0.0));
        self
    }

    /// Sets horizontal column gap in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `f32` - Column gap in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn column_gap(mut self, gap: f32) -> Self {
        let _: &mut LayoutStyle = self.get_mut_layout().set_column_gap(gap.max(0.0));
        self
    }

    /// Sets per-corner border radii in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `CornerRadius` - Per-corner border radii.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn corner_radius(mut self, radius: CornerRadius) -> Self {
        let _: &mut PaintStyle = self.get_mut_paint().set_radius(radius);
        self
    }

    /// Sets line-height multiplier relative to font size (clamped to at least `0.5`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `f32` - Line-height multiplier.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn line_height(mut self, line_height: f32) -> Self {
        let _: &mut TextStyle = self.get_mut_text().set_line_height(line_height.max(0.5));
        self
    }

    /// Sets inter-glyph letter spacing in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `f32` - Letter spacing in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn letter_spacing(mut self, letter_spacing: f32) -> Self {
        let _: &mut TextStyle = self.get_mut_text().set_letter_spacing(letter_spacing);
        self
    }

    /// Enables or disables text underline decoration.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `bool` - Whether underline decoration is enabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn underline(mut self, underline: bool) -> Self {
        let _: &mut TextStyle = self.get_mut_text().set_underline(underline);
        self
    }

    /// Enables or disables text strikethrough decoration.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `bool` - Whether strikethrough decoration is enabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn strikethrough(mut self, strikethrough: bool) -> Self {
        let _: &mut TextStyle = self.get_mut_text().set_strikethrough(strikethrough);
        self
    }

    /// Sets 2D paint-time affine transform.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source style.
    /// - `Transform2D` - 2D affine transform.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated style.
    #[must_use]
    #[inline(always)]
    pub fn transform(mut self, transform: Transform2D) -> Self {
        let _: &mut PaintStyle = self.get_mut_paint().set_transform(transform);
        self
    }

    /// Merges all non-default layout, paint, and text properties from `overrides` onto `self`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Base component or element style.
    /// - `Self` - Override style whose non-default fields replace base fields.
    ///
    /// # Returns
    ///
    /// - `Self` - Combined style with overrides applied.
    #[must_use]
    pub fn merge(mut self, overrides: Self) -> Self {
        let def: Self = Self::default();
        let ol: LayoutStyle = overrides.get_layout();
        let layout_style: LayoutStyle = def.get_layout();
        let ml: &mut LayoutStyle = self.get_mut_layout();
        if ol.get_display() != layout_style.get_display() {
            let _: &mut LayoutStyle = ml.set_display(ol.get_display());
        }
        if ol.get_direction() != layout_style.get_direction() {
            let _: &mut LayoutStyle = ml.set_direction(ol.get_direction());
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
        if ol.get_grid_col_span() != layout_style.get_grid_col_span() {
            let _: &mut LayoutStyle = ml.set_grid_col_span(ol.get_grid_col_span());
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
        if op.get_disable_auto_interactive_tint() != dp.get_disable_auto_interactive_tint() {
            let _: &mut PaintStyle =
                mp.set_disable_auto_interactive_tint(op.get_disable_auto_interactive_tint());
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
            Some(extra) => self.merge(extra),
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

/// Scalar resolution helpers for `FlexFactor`.
impl FlexFactor {
    /// Resolves this typed flex factor into a finite non-negative `f32`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Typed flex grow/shrink factor.
    ///
    /// # Returns
    ///
    /// - `f32` - Non-negative finite flex factor.
    #[must_use]
    #[inline(always)]
    pub fn value(self) -> f32 {
        match self {
            Self::None => 0.0,
            Self::One => 1.0,
            Self::Number(raw) if raw.is_finite() => raw.max(0.0),
            Self::Number(_) => 0.0,
        }
    }
}

/// Scalar resolution helpers for `Opacity`.
impl Opacity {
    /// Resolves this typed opacity into a finite alpha factor clamped to `[0.0, 1.0]`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Typed opacity specification.
    ///
    /// # Returns
    ///
    /// - `f32` - Finite opacity in `[0.0, 1.0]`.
    #[must_use]
    #[inline(always)]
    pub fn factor(self) -> f32 {
        match self {
            Self::Transparent => 0.0,
            Self::Opaque => 1.0,
            Self::Number(raw) => safe_clamp_f32(raw, 0.0, 1.0),
            Self::Percent(pct) => safe_clamp_f32(pct * 0.01, 0.0, 1.0),
        }
    }
}

/// Scalar resolution helpers for `LineHeight`.
impl LineHeight {
    /// Resolves this typed line-height into a finite multiplier `>= 0.5`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Typed line-height specification.
    ///
    /// # Returns
    ///
    /// - `f32` - Finite line-height multiplier.
    #[must_use]
    #[inline(always)]
    pub fn multiplier(self) -> f32 {
        match self {
            Self::Normal => 1.4,
            Self::Tight => 1.2,
            Self::Relaxed => 1.6,
            Self::Number(raw) if raw.is_finite() => raw.max(0.5),
            Self::Number(_) => 1.4,
        }
    }
}

/// Scalar resolution helpers for `Ratio`.
impl Ratio {
    /// Resolves this typed aspect ratio into a positive finite `width / height` ratio if valid.
    ///
    /// # Arguments
    ///
    /// - `Self` - Typed aspect ratio specification.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Positive finite `width / height` ratio, or `None` for invalid inputs.
    #[must_use]
    #[inline(always)]
    pub fn value(self) -> Option<f32> {
        match self {
            Self::Square => Some(1.0),
            Self::Wide => Some(16.0 / 9.0),
            Self::Classic => Some(4.0 / 3.0),
            Self::Number(raw) if raw > 0.0 && raw.is_finite() => Some(raw),
            Self::Fraction(width, height)
                if width > 0.0 && height > 0.0 && width.is_finite() && height.is_finite() =>
            {
                let ratio: f32 = width / height;
                if ratio > 0.0 && ratio.is_finite() {
                    Some(ratio)
                } else {
                    None
                }
            }
            Self::Number(_) | Self::Fraction(_, _) => None,
        }
    }
}

/// Scalar resolution helpers for `ZIndex`.
impl ZIndex {
    /// Resolves this typed stacking layer into its integer `i32` level.
    ///
    /// # Arguments
    ///
    /// - `Self` - Typed z-index layer.
    ///
    /// # Returns
    ///
    /// - `i32` - Integer stacking layer.
    #[must_use]
    #[inline(always)]
    pub const fn level(self) -> i32 {
        match self {
            Self::Base => 0,
            Self::Layer(value) => value,
        }
    }
}

/// Scalar resolution helpers for `GridTracks`.
impl GridTracks {
    /// Resolves this typed grid column track specification into a column count `>= 1`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Typed grid column tracks.
    ///
    /// # Returns
    ///
    /// - `u16` - Column count clamped to at least `1`.
    #[must_use]
    pub fn count(self) -> u16 {
        match self {
            Self::Single => 1,
            Self::Count(columns) => columns.max(1),
            Self::Template(id) => GridTrackTemplate::lookup(id)
                .map_or(1, |tpl: GridTrackTemplate| (tpl.get_count() as u16).max(1)),
        }
    }

    /// Parses and interns a CSS `grid-template-columns` string (`"220px 1fr 2fr"`, `"repeat(3, 1fr)"`, `"minmax(160px, 1fr) 2fr"`).
    ///
    /// # Arguments
    ///
    /// - `&str` - CSS Grid column template specification.
    ///
    /// # Returns
    ///
    /// - `Self` - `GridTracks::Template` when parsed, falling back to `GridTracks::Single`.
    #[must_use]
    pub fn template(spec: &str) -> Self {
        match GridTrackTemplate::parse(spec) {
            Some(tpl) => Self::from_template(tpl),
            None => Self::Single,
        }
    }

    /// Interns an explicit `GridTrackTemplate` into a lightweight `Copy` `GridTracks::Template` handle.
    ///
    /// # Arguments
    ///
    /// - `GridTrackTemplate` - Explicit track template.
    ///
    /// # Returns
    ///
    /// - `Self` - Interned `GridTracks::Template` variant.
    #[must_use]
    pub fn from_template(template: GridTrackTemplate) -> Self {
        let id: u16 = template.intern();
        if id == 0 {
            Self::Count((template.get_count() as u16).max(1))
        } else {
            Self::Template(id)
        }
    }

    /// Returns the interned `GridTrackTemplate` identifier (`0` for uniform equal-width tracks).
    ///
    /// # Arguments
    ///
    /// - `Self` - Typed grid column tracks.
    ///
    /// # Returns
    ///
    /// - `u16` - Interned template identifier or `0`.
    #[must_use]
    #[inline(always)]
    pub const fn template_id(self) -> u16 {
        match self {
            Self::Template(id) => id,
            Self::Single | Self::Count(_) => 0,
        }
    }
}

/// Scalar resolution helpers for `GridSpan`.
impl GridSpan {
    /// Resolves this typed grid span into a column count `>= 1`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Typed grid span.
    ///
    /// # Returns
    ///
    /// - `u16` - Column span clamped to at least `1`.
    #[must_use]
    #[inline(always)]
    pub const fn columns(self) -> u16 {
        match self {
            Self::Single => 1,
            Self::Columns(span) => {
                if span < 1 {
                    1
                } else {
                    span
                }
            }
        }
    }
}

/// Conversion helpers for `Toggle`.
impl Toggle {
    /// Converts a boolean flag into `Toggle::On` or `Toggle::Off`.
    ///
    /// # Arguments
    ///
    /// - `bool` - Source boolean flag.
    ///
    /// # Returns
    ///
    /// - `Self` - Corresponding `Toggle` variant.
    #[must_use]
    #[inline(always)]
    pub const fn from_bool(enabled: bool) -> Self {
        if enabled { Self::On } else { Self::Off }
    }

    /// Returns `true` when `self` is `Toggle::On`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Toggle state.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for `Toggle::On`, `false` for `Toggle::Off`.
    #[must_use]
    #[inline(always)]
    pub const fn is_on(self) -> bool {
        matches!(self, Self::On)
    }
}

/// Infallible conversion from `bool` to `Toggle`.
impl From<bool> for Toggle {
    /// Converts `enabled` into `Toggle::On` or `Toggle::Off`.
    ///
    /// # Arguments
    ///
    /// - `bool` - Source boolean flag.
    ///
    /// # Returns
    ///
    /// - `Self` - Corresponding `Toggle` variant.
    #[inline(always)]
    fn from(enabled: bool) -> Self {
        Self::from_bool(enabled)
    }
}

/// `StyleApply` implementation for `Width` domain rules.
impl StyleApply for Width {
    /// Applies a `Width` dimension rule directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Width domain rule variant.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        match self {
            Self::Size(width) => {
                let _: &mut LayoutStyle = style.get_mut_layout().set_width(width);
            }
            Self::Min(min_width) => {
                let _: &mut LayoutStyle = style.get_mut_layout().set_min_width(min_width);
            }
            Self::Max(max_width) => {
                let _: &mut LayoutStyle = style.get_mut_layout().set_max_width(max_width);
            }
        }
    }
}

/// `StyleApply` implementation for `Height` domain rules.
impl StyleApply for Height {
    /// Applies a `Height` dimension rule directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Height domain rule variant.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        match self {
            Self::Size(height) => {
                let _: &mut LayoutStyle = style.get_mut_layout().set_height(height);
            }
            Self::Min(min_height) => {
                let _: &mut LayoutStyle = style.get_mut_layout().set_min_height(min_height);
            }
            Self::Max(max_height) => {
                let _: &mut LayoutStyle = style.get_mut_layout().set_max_height(max_height);
            }
        }
    }
}

/// `StyleApply` implementation for `Aspect` domain rules.
impl StyleApply for Aspect {
    /// Applies an `Aspect` ratio rule directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Aspect domain rule variant.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        match self {
            Self::Ratio(ratio) => {
                if let Some(resolved) = ratio.value() {
                    let _: &mut LayoutStyle =
                        style.get_mut_layout().set_aspect_ratio(Some(resolved));
                }
            }
        }
    }
}

/// `StyleApply` implementation for `Flex` domain rules.
impl StyleApply for Flex {
    /// Applies a `Flex` domain rule directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Flexbox domain rule variant.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        match self {
            Self::Direction(direction) => {
                let _: &mut Style = style.set_direction_in_place(direction);
            }
            Self::Wrap(wrap) => {
                let _: &mut LayoutStyle = style.get_mut_layout().set_flex_wrap(wrap);
            }
            Self::AlignItems(align) => {
                let _: &mut LayoutStyle = style.get_mut_layout().set_align_items(align);
            }
            Self::AlignSelf(align_self) => {
                let _: &mut LayoutStyle = style.get_mut_layout().set_align_self(align_self);
            }
            Self::JustifyContent(justify) => {
                let _: &mut LayoutStyle = style.get_mut_layout().set_justify_content(justify);
            }
            Self::Grow(grow) => {
                let _: &mut LayoutStyle = style.get_mut_layout().set_flex_grow(grow.value());
            }
            Self::Shrink(shrink) => {
                let _: &mut LayoutStyle = style.get_mut_layout().set_flex_shrink(shrink.value());
            }
            Self::Basis(basis) => {
                let _: &mut LayoutStyle = style.get_mut_layout().set_flex_basis(basis);
            }
        }
    }
}

/// `StyleApply` implementation for `Layout` domain rules.
impl StyleApply for Layout {
    /// Applies a `Layout` domain rule directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Box layout domain rule variant.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        match self {
            Self::Display(display) => {
                let _: &mut LayoutStyle = style.get_mut_layout().set_display(display);
            }
            Self::Position(position) => {
                let _: &mut LayoutStyle = style.get_mut_layout().set_position(position);
            }
            Self::Overflow(overflow) => {
                let _: &mut LayoutStyle = style.get_mut_layout().set_overflow(overflow);
            }
            Self::ZIndex(z_index) => {
                let _: &mut LayoutStyle = style.get_mut_layout().set_z_index(z_index.level());
            }
            Self::GridColumns(columns) => {
                let _: &mut Style = style.set_grid_in_place(columns.count());
                let _: &mut LayoutStyle = style
                    .get_mut_layout()
                    .set_grid_template_id(columns.template_id());
            }
            Self::GridSpan(span) => {
                let _: &mut LayoutStyle = style.get_mut_layout().set_grid_col_span(span.columns());
            }
            Self::Transform(transform) => {
                let _: &mut PaintStyle = style.get_mut_paint().set_transform(transform);
            }
        }
    }
}

/// `StyleApply` implementation for `Space` domain rules.
impl StyleApply for Space {
    /// Applies a `Space` spacing or inset rule directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Spacing domain rule variant.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        match self {
            Self::Padding(padding) => {
                let _: &mut LayoutStyle = style.get_mut_layout().set_padding(padding);
            }
            Self::Margin(margin) => {
                let _: &mut LayoutStyle = style.get_mut_layout().set_margin(margin);
            }
            Self::Gap(gap) => {
                let _: &mut Style = style.set_gap_in_place(gap.to_px_or(0.0));
            }
            Self::RowGap(gap) => {
                let _: &mut LayoutStyle = style
                    .get_mut_layout()
                    .set_row_gap(gap.to_px_or(0.0).max(0.0));
            }
            Self::ColumnGap(gap) => {
                let _: &mut LayoutStyle = style
                    .get_mut_layout()
                    .set_column_gap(gap.to_px_or(0.0).max(0.0));
            }
            Self::Inset(inset) => {
                let _: &mut LayoutStyle = style
                    .get_mut_layout()
                    .set_top(inset.try_get_top())
                    .set_right(inset.try_get_right())
                    .set_bottom(inset.try_get_bottom())
                    .set_left(inset.try_get_left());
            }
        }
    }
}

/// `StyleApply` implementation for `Paint` domain rules.
impl StyleApply for Paint {
    /// Applies a `Paint` visual rule directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Paint domain rule variant.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        match self {
            Self::Background(color) => {
                let _: &mut Style = style.set_background_in_place(color);
            }
            Self::Gradient(gradient) => {
                let _: &mut PaintStyle = style.get_mut_paint().set_gradient(Some(gradient));
            }
            Self::Border(border) => {
                let _: &mut PaintStyle = style.get_mut_paint().set_border(border);
            }
            Self::FocusRing(ring) => {
                let border: Border = Border::new(ring.get_width().max(0.0), ring.get_color());
                let _: &mut PaintStyle = style.get_mut_paint().set_focus_ring(Some(border));
            }
            Self::Radius(radius) => {
                let _: &mut Style = style.set_radius_in_place(radius.to_px_or(0.0));
            }
            Self::CornerRadius(corner_radius) => {
                let _: &mut PaintStyle = style.get_mut_paint().set_radius(corner_radius);
            }
            Self::Shadow(shadow) => {
                let _: &mut PaintStyle = style.get_mut_paint().set_shadow(Some(shadow));
            }
            Self::Opacity(opacity) => {
                let _: &mut Style = style.set_opacity_in_place(opacity.factor());
            }
        }
    }
}

/// `StyleApply` implementation for `Text` domain rules.
impl StyleApply for Text {
    /// Applies a `Text` typography or selection rule directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Typography domain rule variant.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        match self {
            Self::Color(color) => {
                let _: &mut Style = style.set_color_in_place(color);
            }
            Self::Size(size) => {
                let fallback: f32 = style.text_ref().get_font_size();
                let _: &mut Style = style.set_font_size_in_place(size.to_px_or(fallback));
            }
            Self::Weight(weight) => {
                let _: &mut TextStyle = style.get_mut_text().set_weight(weight);
            }
            Self::Family(family) => {
                let _: &mut TextStyle = style.get_mut_text().set_family(family);
            }
            Self::Align(align) => {
                let _: &mut TextStyle = style.get_mut_text().set_align(align);
            }
            Self::Overflow(overflow) => {
                let _: &mut TextStyle = style.get_mut_text().set_overflow(overflow);
            }
            Self::LineHeight(line_height) => {
                let _: &mut TextStyle = style
                    .get_mut_text()
                    .set_line_height(line_height.multiplier());
            }
            Self::LetterSpacing(letter_spacing) => {
                let _: &mut TextStyle = style
                    .get_mut_text()
                    .set_letter_spacing(letter_spacing.to_px_or(0.0));
            }
            Self::Italic(italic) => {
                let _: &mut TextStyle = style.get_mut_text().set_italic(italic.is_on());
            }
            Self::Underline(underline) => {
                let _: &mut TextStyle = style.get_mut_text().set_underline(underline.is_on());
            }
            Self::Strikethrough(strikethrough) => {
                let _: &mut TextStyle = style
                    .get_mut_text()
                    .set_strikethrough(strikethrough.is_on());
            }
            Self::Selectable(selectable) => {
                let mode: TextSelectMode = if selectable.is_on() {
                    TextSelectMode::SelectAndCopy
                } else {
                    TextSelectMode::None
                };
                let _: &mut TextStyle = style.get_mut_text().set_text_select(Some(mode));
            }
            Self::SelectMode(mode) => {
                let _: &mut TextStyle = style.get_mut_text().set_text_select(Some(mode));
            }
            Self::SelectionColor(color) => {
                let _: &mut TextStyle = style.get_mut_text().set_selection_color(Some(color));
            }
        }
    }
}

/// `StyleApply` implementation for `Interact` domain rules.
impl StyleApply for Interact {
    /// Applies an `Interact` pointer or propagation rule directly in place onto `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Interaction domain rule variant.
    /// - `&mut Style` - Style accumulator mutated in place.
    #[inline(always)]
    fn apply_in_place(self, style: &mut Style) {
        match self {
            Self::Cursor(cursor) => {
                let _: &mut PaintStyle = style.get_mut_paint().set_cursor(cursor);
            }
            Self::PointerEvents(pointer_events) => {
                let _: &mut PaintStyle = style.get_mut_paint().set_pointer_events(pointer_events);
            }
            Self::StopScroll(stop) => {
                let _: &mut PaintStyle = style
                    .get_mut_paint()
                    .set_stop_scroll_propagation(stop.is_on());
            }
            Self::StopEvent(stop) => {
                let _: &mut PaintStyle = style
                    .get_mut_paint()
                    .set_stop_event_propagation(stop.is_on());
            }
        }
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
            *style = (*style).merge(extra);
        }
    }
}
