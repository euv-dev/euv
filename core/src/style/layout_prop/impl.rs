use super::*;

/// Default layout style matching standard Flexbox defaults.
impl Default for LayoutStyle {
    /// Creates default layout properties (`Flex`, `Row`, `flex_shrink: 1.0`).
    ///
    /// # Returns
    ///
    /// - `Self` - Default `LayoutStyle`.
    #[inline(always)]
    fn default() -> Self {
        Self {
            flags: 0,
            length_tags: 0,
            length_vals: [0.0; 7],
            flex_grow: 0.0,
            flex_shrink: 1.0,
            margin: Edges::default(),
            padding: Edges::default(),
            row_gap: 0.0,
            column_gap: 0.0,
            top_val: f32::NAN,
            right_val: f32::NAN,
            bottom_val: f32::NAN,
            left_val: f32::NAN,
            aspect_ratio_val: f32::NAN,
            z_index: 0,
            grid_columns: 1,
            grid_col_span: 1,
        }
    }
}

/// Sentinel-aware value equality for compact `LayoutStyle`.
impl PartialEq for LayoutStyle {
    /// Compares two `LayoutStyle` values treating matching `f32::NAN` sentinels as equal `None` options.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Left-hand layout style.
    /// - `&Self` - Right-hand layout style.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when all layout properties match identically.
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.get_flags() == other.get_flags()
            && self.get_length_tags() == other.get_length_tags()
            && self.get_length_vals() == other.get_length_vals()
            && self.get_flex_grow() == other.get_flex_grow()
            && self.get_flex_shrink() == other.get_flex_shrink()
            && self.get_margin() == other.get_margin()
            && self.get_padding() == other.get_padding()
            && self.get_row_gap() == other.get_row_gap()
            && self.get_column_gap() == other.get_column_gap()
            && Self::opt_f32_eq(self.get_top_val(), other.get_top_val())
            && Self::opt_f32_eq(self.get_right_val(), other.get_right_val())
            && Self::opt_f32_eq(self.get_bottom_val(), other.get_bottom_val())
            && Self::opt_f32_eq(self.get_left_val(), other.get_left_val())
            && Self::opt_f32_eq(self.get_aspect_ratio_val(), other.get_aspect_ratio_val())
            && self.get_z_index() == other.get_z_index()
            && self.get_grid_columns() == other.get_grid_columns()
            && self.get_grid_col_span() == other.get_grid_col_span()
    }
}

/// Breakpoint classification helpers.
impl Breakpoint {
    /// Classifies a logical viewport width into its canonical responsive breakpoint.
    ///
    /// # Arguments
    ///
    /// - `f32` - Logical viewport width in pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Matching `Breakpoint`.
    #[must_use]
    #[inline(always)]
    pub fn from_width(width: f32) -> Self {
        if width < 768.0 {
            Self::Compact
        } else if width < 1024.0 {
            Self::Medium
        } else {
            Self::Expanded
        }
    }

    /// Returns true when the viewport is compact mobile width (`< 768px`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Breakpoint value.
    ///
    /// # Returns
    ///
    /// - `bool` - True for `Compact`.
    #[must_use]
    #[inline(always)]
    pub fn is_compact(&self) -> bool {
        *self == Self::Compact
    }
}

/// Packed enum, tagged length, and sentinel offset accessors for `LayoutStyle`.
impl LayoutStyle {
    /// Compares two `f32::NAN`-sentinel optional floats where two `NaN`s represent equal `None` values.
    ///
    /// # Arguments
    ///
    /// - `f32` - First sentinel-encoded float.
    /// - `f32` - Second sentinel-encoded float.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when both are `NaN` or numerically equal.
    #[must_use]
    #[inline(always)]
    fn opt_f32_eq(alpha_val: f32, blue_val: f32) -> bool {
        (alpha_val.is_nan() && blue_val.is_nan()) || alpha_val == blue_val
    }

    /// Decodes a `f32::NAN`-sentinel float back into `Option<f32>`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Sentinel-encoded float.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - `None` for `NaN`, otherwise `Some(val)`.
    #[must_use]
    #[inline(always)]
    fn decode_opt_f32(val: f32) -> Option<f32> {
        if val.is_nan() { None } else { Some(val) }
    }

    /// Encodes `Option<f32>` into a `f32::NAN`-sentinel float.
    ///
    /// # Arguments
    ///
    /// - `Option<f32>` - Optional float value.
    ///
    /// # Returns
    ///
    /// - `f32` - Underlying float or `f32::NAN` for `None`.
    #[must_use]
    #[inline(always)]
    fn encode_opt_f32(val: Option<f32>) -> f32 {
        val.unwrap_or(f32::NAN)
    }

    /// Reads a packed `Length` slot from `length_tags` and `length_vals`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout style reference.
    /// - `usize` - Slot index in `0..7`.
    ///
    /// # Returns
    ///
    /// - `Length` - Decoded length unit and value.
    #[must_use]
    #[inline(always)]
    fn read_length(&self, slot: usize) -> Length {
        let shift: u32 = (slot as u32) * LENGTH_TAG_BITS;
        let tag: u32 = (self.get_length_tags() >> shift) & LENGTH_TAG_MASK;
        let val: f32 = self.get_length_vals()[slot];
        match tag {
            1 => Length::Number(val),
            2 => Length::Percent(val),
            3 => Length::Fraction(val),
            4 => Length::ViewportWidth(val),
            5 => Length::ViewportHeight(val),
            6 => Length::FitContent,
            _ => Length::Auto,
        }
    }

    /// Writes a packed `Length` slot into `length_tags` and `length_vals`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout style.
    /// - `usize` - Slot index in `0..7`.
    /// - `Length` - Replacement length value.
    #[inline(always)]
    fn write_length(&mut self, slot: usize, length: Length) {
        let (tag, val): (u32, f32) = match length {
            Length::Auto => (0, 0.0),
            Length::Number(item_val) => (1, item_val),
            Length::Percent(tex_v) => (2, tex_v),
            Length::Fraction(bary_v) => (3, bary_v),
            Length::ViewportWidth(sample_val) => (4, sample_val),
            Length::ViewportHeight(item_val_primary) => (5, item_val_primary),
            Length::FitContent => (6, 0.0),
        };
        let shift: u32 = (slot as u32) * LENGTH_TAG_BITS;
        let cleared: u32 = self.get_length_tags() & !(LENGTH_TAG_MASK << shift);
        let _: &mut Self = self.set_length_tags(cleared | (tag << shift));
        self.get_mut_length_vals()[slot] = val;
    }

    /// Writes a bit-packed enum field into `flags`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout style.
    /// - `u32` - Bit shift inside `flags`.
    /// - `u32` - Unshifted bit mask.
    /// - `u32` - Encoded enum discriminant.
    #[inline(always)]
    fn write_flag_bits(&mut self, shift: u32, mask: u32, bits: u32) {
        let cleared: u32 = self.get_flags() & !(mask << shift);
        let _: &mut Self = self.set_flags(cleared | ((bits & mask) << shift));
    }

    /// Returns the box `Display` mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout style reference.
    ///
    /// # Returns
    ///
    /// - `Display` - Active display mode.
    #[must_use]
    #[inline(always)]
    pub fn get_display(&self) -> Display {
        match (self.get_flags() >> LAYOUT_DISPLAY_SHIFT) & LAYOUT_FLAG_MASK_2 {
            1 => Display::Block,
            2 => Display::Grid,
            3 => Display::None,
            _ => Display::Flex,
        }
    }

    /// Sets the box `Display` mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout style.
    /// - `Display` - Replacement display mode.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable layout style for chaining.
    #[inline(always)]
    pub fn set_display(&mut self, value: Display) -> &mut Self {
        let bits: u32 = match value {
            Display::Flex => 0,
            Display::Block => 1,
            Display::Grid => 2,
            Display::None => 3,
        };
        self.write_flag_bits(LAYOUT_DISPLAY_SHIFT, LAYOUT_FLAG_MASK_2, bits);
        self
    }

    /// Returns the positioning strategy (`Relative`, `Absolute`, `Fixed`, `Sticky`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout style reference.
    ///
    /// # Returns
    ///
    /// - `Position` - Active positioning mode.
    #[must_use]
    #[inline(always)]
    pub fn get_position(&self) -> Position {
        match (self.get_flags() >> LAYOUT_POSITION_SHIFT) & LAYOUT_FLAG_MASK_2 {
            1 => Position::Absolute,
            2 => Position::Fixed,
            3 => Position::Sticky,
            _ => Position::Relative,
        }
    }

    /// Sets the positioning strategy.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout style.
    /// - `Position` - Replacement positioning mode.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable layout style for chaining.
    #[inline(always)]
    pub fn set_position(&mut self, value: Position) -> &mut Self {
        let bits: u32 = match value {
            Position::Relative => 0,
            Position::Absolute => 1,
            Position::Fixed => 2,
            Position::Sticky => 3,
        };
        self.write_flag_bits(LAYOUT_POSITION_SHIFT, LAYOUT_FLAG_MASK_2, bits);
        self
    }

    /// Returns the flex main-axis direction.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout style reference.
    ///
    /// # Returns
    ///
    /// - `FlexDirection` - Active flex direction.
    #[must_use]
    #[inline(always)]
    pub fn get_flex_direction(&self) -> FlexDirection {
        match (self.get_flags() >> LAYOUT_FLEX_DIR_SHIFT) & LAYOUT_FLAG_MASK_2 {
            1 => FlexDirection::Column,
            2 => FlexDirection::RowReverse,
            3 => FlexDirection::ColumnReverse,
            _ => FlexDirection::Row,
        }
    }

    /// Sets the flex main-axis direction.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout style.
    /// - `FlexDirection` - Replacement flex direction.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable layout style for chaining.
    #[inline(always)]
    pub fn set_flex_direction(&mut self, value: FlexDirection) -> &mut Self {
        let bits: u32 = match value {
            FlexDirection::Row => 0,
            FlexDirection::Column => 1,
            FlexDirection::RowReverse => 2,
            FlexDirection::ColumnReverse => 3,
        };
        self.write_flag_bits(LAYOUT_FLEX_DIR_SHIFT, LAYOUT_FLAG_MASK_2, bits);
        self
    }

    /// Returns the flex wrapping mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout style reference.
    ///
    /// # Returns
    ///
    /// - `FlexWrap` - Active flex wrap mode.
    #[must_use]
    #[inline(always)]
    pub fn get_flex_wrap(&self) -> FlexWrap {
        match (self.get_flags() >> LAYOUT_FLEX_WRAP_SHIFT) & LAYOUT_FLAG_MASK_2 {
            1 => FlexWrap::Wrap,
            _ => FlexWrap::NoWrap,
        }
    }

    /// Sets the flex wrapping mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout style.
    /// - `FlexWrap` - Replacement flex wrap mode.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable layout style for chaining.
    #[inline(always)]
    pub fn set_flex_wrap(&mut self, value: FlexWrap) -> &mut Self {
        let bits: u32 = match value {
            FlexWrap::NoWrap => 0,
            FlexWrap::Wrap => 1,
        };
        self.write_flag_bits(LAYOUT_FLEX_WRAP_SHIFT, LAYOUT_FLAG_MASK_2, bits);
        self
    }

    /// Returns main-axis content justification.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout style reference.
    ///
    /// # Returns
    ///
    /// - `JustifyContent` - Active justification mode.
    #[must_use]
    #[inline(always)]
    pub fn get_justify_content(&self) -> JustifyContent {
        match (self.get_flags() >> LAYOUT_JUSTIFY_SHIFT) & LAYOUT_FLAG_MASK_3 {
            1 => JustifyContent::Center,
            2 => JustifyContent::End,
            3 => JustifyContent::SpaceBetween,
            4 => JustifyContent::SpaceAround,
            5 => JustifyContent::SpaceEvenly,
            _ => JustifyContent::Start,
        }
    }

    /// Sets main-axis content justification.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout style.
    /// - `JustifyContent` - Replacement justification mode.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable layout style for chaining.
    #[inline(always)]
    pub fn set_justify_content(&mut self, value: JustifyContent) -> &mut Self {
        let bits: u32 = match value {
            JustifyContent::Start => 0,
            JustifyContent::Center => 1,
            JustifyContent::End => 2,
            JustifyContent::SpaceBetween => 3,
            JustifyContent::SpaceAround => 4,
            JustifyContent::SpaceEvenly => 5,
        };
        self.write_flag_bits(LAYOUT_JUSTIFY_SHIFT, LAYOUT_FLAG_MASK_3, bits);
        self
    }

    /// Returns cross-axis alignment for children.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout style reference.
    ///
    /// # Returns
    ///
    /// - `AlignItems` - Active cross-axis alignment.
    #[must_use]
    #[inline(always)]
    pub fn get_align_items(&self) -> AlignItems {
        match (self.get_flags() >> LAYOUT_ALIGN_ITEMS_SHIFT) & LAYOUT_FLAG_MASK_3 {
            1 => AlignItems::Start,
            2 => AlignItems::Center,
            3 => AlignItems::End,
            4 => AlignItems::Baseline,
            _ => AlignItems::Stretch,
        }
    }

    /// Sets cross-axis alignment for children.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout style.
    /// - `AlignItems` - Replacement cross-axis alignment.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable layout style for chaining.
    #[inline(always)]
    pub fn set_align_items(&mut self, value: AlignItems) -> &mut Self {
        let bits: u32 = match value {
            AlignItems::Stretch => 0,
            AlignItems::Start => 1,
            AlignItems::Center => 2,
            AlignItems::End => 3,
            AlignItems::Baseline => 4,
        };
        self.write_flag_bits(LAYOUT_ALIGN_ITEMS_SHIFT, LAYOUT_FLAG_MASK_3, bits);
        self
    }

    /// Returns per-item cross-axis alignment override.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout style reference.
    ///
    /// # Returns
    ///
    /// - `AlignSelf` - Active self-alignment override.
    #[must_use]
    #[inline(always)]
    pub fn get_align_self(&self) -> AlignSelf {
        match (self.get_flags() >> LAYOUT_ALIGN_SELF_SHIFT) & LAYOUT_FLAG_MASK_3 {
            1 => AlignSelf::Stretch,
            2 => AlignSelf::Start,
            3 => AlignSelf::Center,
            4 => AlignSelf::End,
            5 => AlignSelf::Baseline,
            _ => AlignSelf::Auto,
        }
    }

    /// Sets per-item cross-axis alignment override.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout style.
    /// - `AlignSelf` - Replacement self-alignment override.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable layout style for chaining.
    #[inline(always)]
    pub fn set_align_self(&mut self, value: AlignSelf) -> &mut Self {
        let bits: u32 = match value {
            AlignSelf::Auto => 0,
            AlignSelf::Stretch => 1,
            AlignSelf::Start => 2,
            AlignSelf::Center => 3,
            AlignSelf::End => 4,
            AlignSelf::Baseline => 5,
        };
        self.write_flag_bits(LAYOUT_ALIGN_SELF_SHIFT, LAYOUT_FLAG_MASK_3, bits);
        self
    }

    /// Returns overflow clipping and scrolling behavior.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout style reference.
    ///
    /// # Returns
    ///
    /// - `Overflow` - Active overflow policy.
    #[must_use]
    #[inline(always)]
    pub fn get_overflow(&self) -> Overflow {
        match (self.get_flags() >> LAYOUT_OVERFLOW_SHIFT) & LAYOUT_FLAG_MASK_2 {
            1 => Overflow::Hidden,
            2 => Overflow::Scroll,
            _ => Overflow::Visible,
        }
    }

    /// Sets overflow clipping and scrolling behavior.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout style.
    /// - `Overflow` - Replacement overflow policy.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable layout style for chaining.
    #[inline(always)]
    pub fn set_overflow(&mut self, value: Overflow) -> &mut Self {
        let bits: u32 = match value {
            Overflow::Visible => 0,
            Overflow::Hidden => 1,
            Overflow::Scroll => 2,
        };
        self.write_flag_bits(LAYOUT_OVERFLOW_SHIFT, LAYOUT_FLAG_MASK_2, bits);
        self
    }

    /// Returns the horizontal layout writing direction (`Ltr` or `Rtl`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout style reference.
    ///
    /// # Returns
    ///
    /// - `LayoutDirection` - Active horizontal layout direction.
    #[must_use]
    #[inline(always)]
    pub fn get_direction(&self) -> LayoutDirection {
        if ((self.get_flags() >> LAYOUT_DIRECTION_SHIFT) & LAYOUT_FLAG_MASK_1) == 1 {
            LayoutDirection::Rtl
        } else {
            LayoutDirection::Ltr
        }
    }

    /// Sets the horizontal layout writing direction (`Ltr` or `Rtl`) using bit 19 of `flags` with zero struct growth.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout style.
    /// - `LayoutDirection` - Replacement horizontal layout direction.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable layout style for chaining.
    #[inline(always)]
    pub fn set_direction(&mut self, value: LayoutDirection) -> &mut Self {
        let bits: u32 = match value {
            LayoutDirection::Ltr => 0,
            LayoutDirection::Rtl => 1,
        };
        self.write_flag_bits(LAYOUT_DIRECTION_SHIFT, LAYOUT_FLAG_MASK_1, bits);
        self
    }

    /// Resolves the effective main-axis `FlexDirection` after applying automatic `LayoutDirection::Rtl` horizontal mirroring.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout style reference.
    ///
    /// # Returns
    ///
    /// - `FlexDirection` - Effective flex progression direction (`Row` <-> `RowReverse` under `Rtl`).
    #[must_use]
    #[inline(always)]
    pub fn effective_flex_direction(&self) -> FlexDirection {
        let raw: FlexDirection = self.get_flex_direction();
        if self.get_direction() == LayoutDirection::Rtl {
            match raw {
                FlexDirection::Row => FlexDirection::RowReverse,
                FlexDirection::RowReverse => FlexDirection::Row,
                FlexDirection::Column => FlexDirection::Column,
                FlexDirection::ColumnReverse => FlexDirection::ColumnReverse,
            }
        } else {
            raw
        }
    }

    /// Returns horizontal `(left, right)` padding insets mirrored automatically when `direction == LayoutDirection::Rtl`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout style reference.
    ///
    /// # Returns
    ///
    /// - `(f32, f32)` - Effective `(left, right)` padding pair.
    #[must_use]
    #[inline(always)]
    pub fn effective_horizontal_padding(&self) -> (f32, f32) {
        let pad: Edges = self.get_padding();
        if self.get_direction() == LayoutDirection::Rtl {
            (pad.get_right(), pad.get_left())
        } else {
            (pad.get_left(), pad.get_right())
        }
    }

    /// Returns the flex basis length.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout style reference.
    ///
    /// # Returns
    ///
    /// - `Length` - Flex basis length.
    #[must_use]
    #[inline(always)]
    pub fn get_flex_basis(&self) -> Length {
        self.read_length(LENGTH_SLOT_FLEX_BASIS)
    }

    /// Sets the flex basis length.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout style.
    /// - `Length` - Replacement flex basis.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable layout style for chaining.
    #[inline(always)]
    pub fn set_flex_basis(&mut self, value: Length) -> &mut Self {
        self.write_length(LENGTH_SLOT_FLEX_BASIS, value);
        self
    }

    /// Returns the width length specification.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout style reference.
    ///
    /// # Returns
    ///
    /// - `Length` - Width specification.
    #[must_use]
    #[inline(always)]
    pub fn get_width(&self) -> Length {
        self.read_length(LENGTH_SLOT_WIDTH)
    }

    /// Sets the width length specification.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout style.
    /// - `Length` - Replacement width.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable layout style for chaining.
    #[inline(always)]
    pub fn set_width(&mut self, value: Length) -> &mut Self {
        self.write_length(LENGTH_SLOT_WIDTH, value);
        self
    }

    /// Returns the height length specification.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout style reference.
    ///
    /// # Returns
    ///
    /// - `Length` - Height specification.
    #[must_use]
    #[inline(always)]
    pub fn get_height(&self) -> Length {
        self.read_length(LENGTH_SLOT_HEIGHT)
    }

    /// Sets the height length specification.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout style.
    /// - `Length` - Replacement height.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable layout style for chaining.
    #[inline(always)]
    pub fn set_height(&mut self, value: Length) -> &mut Self {
        self.write_length(LENGTH_SLOT_HEIGHT, value);
        self
    }

    /// Returns the minimum width constraint.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout style reference.
    ///
    /// # Returns
    ///
    /// - `Length` - Minimum width constraint.
    #[must_use]
    #[inline(always)]
    pub fn get_min_width(&self) -> Length {
        self.read_length(LENGTH_SLOT_MIN_WIDTH)
    }

    /// Sets the minimum width constraint.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout style.
    /// - `Length` - Replacement minimum width.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable layout style for chaining.
    #[inline(always)]
    pub fn set_min_width(&mut self, value: Length) -> &mut Self {
        self.write_length(LENGTH_SLOT_MIN_WIDTH, value);
        self
    }

    /// Returns the minimum height constraint.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout style reference.
    ///
    /// # Returns
    ///
    /// - `Length` - Minimum height constraint.
    #[must_use]
    #[inline(always)]
    pub fn get_min_height(&self) -> Length {
        self.read_length(LENGTH_SLOT_MIN_HEIGHT)
    }

    /// Sets the minimum height constraint.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout style.
    /// - `Length` - Replacement minimum height.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable layout style for chaining.
    #[inline(always)]
    pub fn set_min_height(&mut self, value: Length) -> &mut Self {
        self.write_length(LENGTH_SLOT_MIN_HEIGHT, value);
        self
    }

    /// Returns the maximum width constraint.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout style reference.
    ///
    /// # Returns
    ///
    /// - `Length` - Maximum width constraint.
    #[must_use]
    #[inline(always)]
    pub fn get_max_width(&self) -> Length {
        self.read_length(LENGTH_SLOT_MAX_WIDTH)
    }

    /// Sets the maximum width constraint.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout style.
    /// - `Length` - Replacement maximum width.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable layout style for chaining.
    #[inline(always)]
    pub fn set_max_width(&mut self, value: Length) -> &mut Self {
        self.write_length(LENGTH_SLOT_MAX_WIDTH, value);
        self
    }

    /// Returns the maximum height constraint.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout style reference.
    ///
    /// # Returns
    ///
    /// - `Length` - Maximum height constraint.
    #[must_use]
    #[inline(always)]
    pub fn get_max_height(&self) -> Length {
        self.read_length(LENGTH_SLOT_MAX_HEIGHT)
    }

    /// Sets the maximum height constraint.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout style.
    /// - `Length` - Replacement maximum height.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable layout style for chaining.
    #[inline(always)]
    pub fn set_max_height(&mut self, value: Length) -> &mut Self {
        self.write_length(LENGTH_SLOT_MAX_HEIGHT, value);
        self
    }

    /// Returns the optional `top` offset.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout style.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Top offset if specified.
    #[must_use]
    #[inline(always)]
    pub fn top_offset(&self) -> Option<f32> {
        Self::decode_opt_f32(self.get_top_val())
    }

    /// Sets the optional `top` offset.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout style.
    /// - `Option<f32>` - Top offset or `None` to clear.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable layout style for chaining.
    #[inline(always)]
    pub fn set_top(&mut self, value: Option<f32>) -> &mut Self {
        self.set_top_val(Self::encode_opt_f32(value))
    }

    /// Returns the optional `right` offset.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout style.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Right offset if specified.
    #[must_use]
    #[inline(always)]
    pub fn right_offset(&self) -> Option<f32> {
        Self::decode_opt_f32(self.get_right_val())
    }

    /// Sets the optional `right` offset.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout style.
    /// - `Option<f32>` - Right offset or `None` to clear.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable layout style for chaining.
    #[inline(always)]
    pub fn set_right(&mut self, value: Option<f32>) -> &mut Self {
        self.set_right_val(Self::encode_opt_f32(value))
    }

    /// Returns the optional `bottom` offset.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout style.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Bottom offset if specified.
    #[must_use]
    #[inline(always)]
    pub fn bottom_offset(&self) -> Option<f32> {
        Self::decode_opt_f32(self.get_bottom_val())
    }

    /// Sets the optional `bottom` offset.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout style.
    /// - `Option<f32>` - Bottom offset or `None` to clear.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable layout style for chaining.
    #[inline(always)]
    pub fn set_bottom(&mut self, value: Option<f32>) -> &mut Self {
        self.set_bottom_val(Self::encode_opt_f32(value))
    }

    /// Returns the optional `left` offset.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout style.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Left offset if specified.
    #[must_use]
    #[inline(always)]
    pub fn left_offset(&self) -> Option<f32> {
        Self::decode_opt_f32(self.get_left_val())
    }

    /// Sets the optional `left` offset.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout style.
    /// - `Option<f32>` - Left offset or `None` to clear.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable layout style for chaining.
    #[inline(always)]
    pub fn set_left(&mut self, value: Option<f32>) -> &mut Self {
        self.set_left_val(Self::encode_opt_f32(value))
    }

    /// Returns the optional aspect ratio (`width / height`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout style.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Aspect ratio if specified.
    #[must_use]
    #[inline(always)]
    pub fn aspect_ratio_value(&self) -> Option<f32> {
        Self::decode_opt_f32(self.get_aspect_ratio_val())
    }

    /// Sets the optional aspect ratio (`width / height`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout style.
    /// - `Option<f32>` - Positive aspect ratio or `None` to clear.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable layout style for chaining.
    #[inline(always)]
    pub fn set_aspect_ratio(&mut self, value: Option<f32>) -> &mut Self {
        self.set_aspect_ratio_val(Self::encode_opt_f32(value))
    }

    /// Returns the effective stacking order, elevating `Position::Sticky` nodes with default `z_index == 0` above normal-flow siblings.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout style reference.
    ///
    /// # Returns
    ///
    /// - `i32` - Effective stacking order used by painting and hit-testing.
    #[must_use]
    #[inline(always)]
    pub fn effective_z_index(&self) -> i32 {
        let raw_z: i32 = self.get_z_index();
        if raw_z == 0 && self.get_position() == Position::Sticky {
            1
        } else {
            raw_z
        }
    }

    /// Returns the packed 12-bit interned `GridTrackTemplate` identifier (`0` when using uniform `grid_columns`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout style reference.
    ///
    /// # Returns
    ///
    /// - `u16` - Interned grid template identifier (`0..=4095`).
    #[must_use]
    #[inline(always)]
    pub fn get_grid_template_id(&self) -> u16 {
        ((self.get_flags() >> LAYOUT_GRID_TEMPLATE_SHIFT) & LAYOUT_GRID_TEMPLATE_MASK) as u16
    }

    /// Sets the packed 12-bit interned `GridTrackTemplate` identifier inside `flags`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout style.
    /// - `u16` - Interned grid template identifier (`0` clears template to uniform `grid_columns`).
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable layout style for chaining.
    #[inline(always)]
    pub fn set_grid_template_id(&mut self, value: u16) -> &mut Self {
        self.write_flag_bits(
            LAYOUT_GRID_TEMPLATE_SHIFT,
            LAYOUT_GRID_TEMPLATE_MASK,
            (value as u32) & LAYOUT_GRID_TEMPLATE_MASK,
        );
        self
    }

    /// Resolves the interned explicit `GridTrackTemplate` configured on this layout style, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout style reference.
    ///
    /// # Returns
    ///
    /// - `Option<GridTrackTemplate>` - Resolved track template or `None` for uniform equal columns.
    #[must_use]
    pub fn grid_template(&self) -> Option<GridTrackTemplate> {
        GridTrackTemplate::lookup(self.get_grid_template_id())
    }

    /// Interns and binds an explicit `GridTrackTemplate` onto this layout style and synchronizes `grid_columns`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout style.
    /// - `GridTrackTemplate` - Column track template to bind.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable layout style for chaining.
    pub fn set_grid_template(&mut self, template: GridTrackTemplate) -> &mut Self {
        let id: u16 = template.intern();
        let cols: u16 = (template.get_count() as u16).max(1);
        let _: &mut Self = self.set_grid_columns(cols);
        self.set_grid_template_id(id)
    }
}

/// Default single-column `1fr` grid track template.
impl Default for GridTrackTemplate {
    /// Returns a 1-column `1fr` track template.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `GridTrackTemplate`.
    fn default() -> Self {
        Self {
            count: 1,
            tracks: [GridTrack::Fr(1.0); MAX_GRID_TEMPLATE_TRACKS],
        }
    }
}

/// Construction, CSS template parsing, process-wide interning, and stack-only resolution for `GridTrackTemplate`.
impl GridTrackTemplate {
    /// Constructs a uniform equal-share `1fr` template with `columns` tracks (clamped to `1..=MAX_GRID_TEMPLATE_TRACKS`).
    ///
    /// # Arguments
    ///
    /// - `usize` - Number of equal columns.
    ///
    /// # Returns
    ///
    /// - `Self` - Uniform fractional track template.
    #[must_use]
    pub fn equal(columns: usize) -> Self {
        let clamped: usize = columns.clamp(1, MAX_GRID_TEMPLATE_TRACKS);
        Self {
            count: clamped as u8,
            tracks: [GridTrack::Fr(1.0); MAX_GRID_TEMPLATE_TRACKS],
        }
    }

    /// Constructs a `GridTrackTemplate` from an explicit slice of `GridTrack` descriptors.
    ///
    /// # Arguments
    ///
    /// - `&[GridTrack]` - Ordered column track descriptors (empty defaults to single `1fr`).
    ///
    /// # Returns
    ///
    /// - `Self` - Inline grid track template.
    #[must_use]
    pub fn from_tracks(tracks: &[GridTrack]) -> Self {
        if tracks.is_empty() {
            return Self::default();
        }
        let count: usize = tracks.len().min(MAX_GRID_TEMPLATE_TRACKS);
        let mut buf: [GridTrack; MAX_GRID_TEMPLATE_TRACKS] =
            [GridTrack::Fr(1.0); MAX_GRID_TEMPLATE_TRACKS];
        buf[..count].copy_from_slice(&tracks[..count]);
        Self {
            count: count as u8,
            tracks: buf,
        }
    }

    /// Parses a single non-repeat CSS track token (`"240px"`, `"2fr"`, `"auto"`, `"minmax(160px, 1fr)"`, `"minmax(120px, 280px)"`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Trimmed track token.
    ///
    /// # Returns
    ///
    /// - `Option<GridTrack>` - Parsed track descriptor or `None` on invalid syntax.
    #[must_use]
    fn parse_single_track(token: &str) -> Option<GridTrack> {
        let lower: String = token.trim().to_ascii_lowercase();
        if lower.is_empty() {
            return None;
        }
        if lower == GRID_TRACK_TOKEN_AUTO {
            return Some(GridTrack::Auto);
        }
        if let Some(rest) = lower.strip_prefix(GRID_TRACK_PREFIX_MINMAX)
            && let Some(inner) = rest.strip_suffix(')')
        {
            let (min_raw, max_raw): (&str, &str) = inner.split_once(',')?;
            let min_clean: &str = min_raw
                .trim()
                .strip_suffix(GRID_TRACK_SUFFIX_PX)
                .unwrap_or(min_raw.trim());
            let min_px: f32 = min_clean.trim().parse::<f32>().ok()?.max(0.0);
            let max_trimmed: &str = max_raw.trim();
            if let Some(fr_part) = max_trimmed.strip_suffix(GRID_TRACK_SUFFIX_FR) {
                let fr_val: f32 = fr_part.trim().parse::<f32>().ok()?.max(0.0);
                return Some(GridTrack::MinMax(min_px, fr_val));
            }
            let max_clean: &str = max_trimmed
                .strip_suffix(GRID_TRACK_SUFFIX_PX)
                .unwrap_or(max_trimmed);
            let max_px: f32 = max_clean.trim().parse::<f32>().ok()?.max(min_px);
            return Some(GridTrack::MinMaxPx(min_px, max_px));
        }
        if let Some(fr_part) = lower.strip_suffix(GRID_TRACK_SUFFIX_FR) {
            let fr_val: f32 = fr_part.trim().parse::<f32>().ok()?.max(0.0);
            return Some(GridTrack::Fr(fr_val));
        }
        if let Some(px_part) = lower.strip_suffix(GRID_TRACK_SUFFIX_PX) {
            let px_val: f32 = px_part.trim().parse::<f32>().ok()?.max(0.0);
            return Some(GridTrack::Fixed(px_val));
        }
        lower
            .parse::<f32>()
            .ok()
            .map(|px_val: f32| GridTrack::Fixed(px_val.max(0.0)))
    }

    /// Parses a CSS `grid-template-columns` string (`"240px 1fr 2fr"`, `"repeat(3, 1fr)"`, `"minmax(160px, 1fr) 2fr"`, or plain column count `"3"`).
    ///
    /// # Arguments
    ///
    /// - `&str` - CSS Grid track template string.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Parsed `GridTrackTemplate` or `None` when empty/unparseable.
    #[must_use]
    pub fn parse(spec: &str) -> Option<Self> {
        let trimmed: &str = spec.trim();
        if trimmed.is_empty() {
            return None;
        }
        if !trimmed.contains(' ')
            && let Ok(cols) = trimmed.parse::<usize>()
            && cols >= 1
        {
            return Some(Self::equal(cols));
        }
        let mut tracks: [GridTrack; MAX_GRID_TEMPLATE_TRACKS] =
            [GridTrack::Fr(1.0); MAX_GRID_TEMPLATE_TRACKS];
        let mut count: usize = 0;
        let bytes: &[u8] = trimmed.as_bytes();
        let len: usize = bytes.len();
        let mut pos: usize = 0;
        while pos < len && count < MAX_GRID_TEMPLATE_TRACKS {
            while pos < len && bytes[pos].is_ascii_whitespace() {
                pos += 1;
            }
            if pos >= len {
                break;
            }
            let start: usize = pos;
            let mut paren_depth: usize = 0;
            while pos < len {
                let ch: u8 = bytes[pos];
                if ch == b'(' {
                    paren_depth += 1;
                } else if ch == b')' {
                    paren_depth = paren_depth.saturating_sub(1);
                } else if ch.is_ascii_whitespace() && paren_depth == 0 {
                    break;
                }
                pos += 1;
            }
            let token: &str = &trimmed[start..pos];
            let lower: String = token.to_ascii_lowercase();
            if let Some(rest) = lower.strip_prefix(GRID_TRACK_PREFIX_REPEAT)
                && let Some(inner) = rest.strip_suffix(')')
            {
                let (cnt_raw, track_raw): (&str, &str) = inner.split_once(',')?;
                let repeat_n: usize = cnt_raw.trim().parse::<usize>().ok()?.max(1);
                let parsed_track: GridTrack = Self::parse_single_track(track_raw)?;
                for _ in 0..repeat_n {
                    if count >= MAX_GRID_TEMPLATE_TRACKS {
                        break;
                    }
                    tracks[count] = parsed_track;
                    count += 1;
                }
            } else {
                tracks[count] = Self::parse_single_track(token)?;
                count += 1;
            }
        }
        if count == 0 {
            None
        } else {
            Some(Self {
                count: count as u8,
                tracks,
            })
        }
    }

    /// Interns `self` into the deduplicated process-wide registry and returns its 1-based 12-bit identifier.
    ///
    /// # Arguments
    ///
    /// - `Self` - Track template to intern.
    ///
    /// # Returns
    ///
    /// - `u16` - 1-based interned template identifier (`0` only when the registry is saturated or unavailable).
    #[must_use]
    pub fn intern(self) -> u16 {
        let lock: &RwLock<Vec<GridTrackTemplate>> =
            GRID_TEMPLATE_REGISTRY.get_or_init(|| RwLock::new(Vec::new()));
        if let Some(guard) = SafeSync::rwlock_read(lock)
            && let Some(idx) = guard
                .iter()
                .position(|entry: &GridTrackTemplate| *entry == self)
        {
            return (idx + 1) as u16;
        }
        if let Some(mut guard) = SafeSync::rwlock_write(lock) {
            if let Some(idx) = guard
                .iter()
                .position(|entry: &GridTrackTemplate| *entry == self)
            {
                return (idx + 1) as u16;
            }
            if guard.len() < GRID_TEMPLATE_CACHE_CAPACITY {
                guard.push(self);
                return guard.len() as u16;
            }
        }
        0
    }

    /// Looks up a previously interned `GridTrackTemplate` by its 1-based identifier without locking when `id == 0`.
    ///
    /// # Arguments
    ///
    /// - `u16` - 1-based interned template identifier.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Matching template or `None` when `id == 0` or out of range.
    #[must_use]
    pub fn lookup(id: u16) -> Option<Self> {
        if id == 0 {
            return None;
        }
        let lock: &RwLock<Vec<GridTrackTemplate>> = GRID_TEMPLATE_REGISTRY.get()?;
        let guard: RwLockReadGuard<'_, Vec<GridTrackTemplate>> = SafeSync::rwlock_read(lock)?;
        guard.get((id as usize).saturating_sub(1)).copied()
    }

    /// Resolves concrete pixel column widths onto a stack array with zero heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Grid track template.
    /// - `f32` - Available inner container width in logical pixels.
    /// - `f32` - Horizontal column gap in logical pixels.
    ///
    /// # Returns
    ///
    /// - `([f32; MAX_GRID_TEMPLATE_TRACKS], usize)` - Stack array of resolved column widths and active column count.
    #[must_use]
    pub fn resolve_widths(
        &self,
        avail_width: f32,
        col_gap: f32,
    ) -> ([f32; MAX_GRID_TEMPLATE_TRACKS], usize) {
        let count: usize = (self.get_count() as usize).clamp(1, MAX_GRID_TEMPLATE_TRACKS);
        let total_gaps: f32 = col_gap.max(0.0) * (count.saturating_sub(1) as f32);
        let usable: f32 = (avail_width - total_gaps).max(0.0);
        let tracks: [GridTrack; MAX_GRID_TEMPLATE_TRACKS] = self.get_tracks();
        let mut widths: [f32; MAX_GRID_TEMPLATE_TRACKS] = [0.0; MAX_GRID_TEMPLATE_TRACKS];
        let mut flex: [f32; MAX_GRID_TEMPLATE_TRACKS] = [0.0; MAX_GRID_TEMPLATE_TRACKS];
        let mut headroom: [f32; MAX_GRID_TEMPLATE_TRACKS] = [0.0; MAX_GRID_TEMPLATE_TRACKS];
        let mut used: f32 = 0.0;
        let mut total_flex: f32 = 0.0;
        let mut total_headroom: f32 = 0.0;
        let auto_floor: f32 = GRID_DEFAULT_AUTO_MIN_PX.min(usable / (count as f32));
        for idx in 0..count {
            match tracks[idx] {
                GridTrack::Fixed(px) => {
                    let w: f32 = px.max(0.0);
                    widths[idx] = w;
                    used += w;
                }
                GridTrack::Fr(weight) => {
                    let fr: f32 = weight.max(0.0);
                    flex[idx] = fr;
                    total_flex += fr;
                }
                GridTrack::MinMax(min_px, weight) => {
                    let floor_w: f32 = min_px.max(0.0);
                    let fr: f32 = weight.max(0.0);
                    widths[idx] = floor_w;
                    used += floor_w;
                    flex[idx] = fr;
                    total_flex += fr;
                }
                GridTrack::MinMaxPx(min_px, max_px) => {
                    let floor_w: f32 = min_px.max(0.0);
                    let ceil_w: f32 = max_px.max(floor_w);
                    let room: f32 = ceil_w - floor_w;
                    widths[idx] = floor_w;
                    used += floor_w;
                    headroom[idx] = room;
                    total_headroom += room;
                }
                GridTrack::Auto => {
                    widths[idx] = auto_floor;
                    used += auto_floor;
                    flex[idx] = 1.0;
                    total_flex += 1.0;
                }
            }
        }
        let mut free: f32 = (usable - used).max(0.0);
        if free > 0.0 && total_headroom > 0.0 {
            let grow_ratio: f32 = (free / total_headroom).min(1.0);
            for idx in 0..count {
                if headroom[idx] > 0.0 {
                    let add: f32 = headroom[idx] * grow_ratio;
                    widths[idx] += add;
                    free = (free - add).max(0.0);
                }
            }
        }
        if free > 0.0 && total_flex > 0.0 {
            for idx in 0..count {
                if flex[idx] > 0.0 {
                    widths[idx] += free * (flex[idx] / total_flex);
                }
            }
        }
        (widths, count)
    }
}
