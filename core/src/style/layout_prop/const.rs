/// Maximum number of explicit CSS Grid column tracks stored inline in a `GridTrackTemplate`.
pub const MAX_GRID_TEMPLATE_TRACKS: usize = 8;

/// One-bit field mask for packed 2-variant layout enums inside `LayoutStyle::flags`.
pub(crate) const LAYOUT_FLAG_MASK_1: u32 = 0x1;

/// Two-bit field mask for packed 4-variant layout enums inside `LayoutStyle::flags`.
pub(crate) const LAYOUT_FLAG_MASK_2: u32 = 0x3;

/// Three-bit field mask for packed 8-variant layout enums inside `LayoutStyle::flags`.
pub(crate) const LAYOUT_FLAG_MASK_3: u32 = 0x7;

/// Bit shift of `Display` inside `LayoutStyle::flags`.
pub(crate) const LAYOUT_DISPLAY_SHIFT: u32 = 0;

/// Bit shift of `Position` inside `LayoutStyle::flags`.
pub(crate) const LAYOUT_POSITION_SHIFT: u32 = 2;

/// Bit shift of `FlexDirection` inside `LayoutStyle::flags`.
pub(crate) const LAYOUT_FLEX_DIR_SHIFT: u32 = 4;

/// Bit shift of `FlexWrap` inside `LayoutStyle::flags`.
pub(crate) const LAYOUT_FLEX_WRAP_SHIFT: u32 = 6;

/// Bit shift of `JustifyContent` inside `LayoutStyle::flags`.
pub(crate) const LAYOUT_JUSTIFY_SHIFT: u32 = 8;

/// Bit shift of `AlignItems` inside `LayoutStyle::flags`.
pub(crate) const LAYOUT_ALIGN_ITEMS_SHIFT: u32 = 11;

/// Bit shift of `AlignSelf` inside `LayoutStyle::flags`.
pub(crate) const LAYOUT_ALIGN_SELF_SHIFT: u32 = 14;

/// Bit shift of `Overflow` inside `LayoutStyle::flags`.
pub(crate) const LAYOUT_OVERFLOW_SHIFT: u32 = 17;

/// Bit shift of `LayoutDirection` (`Ltr = 0`, `Rtl = 1`) inside `LayoutStyle::flags` (bit 19, zero size overhead).
pub(crate) const LAYOUT_DIRECTION_SHIFT: u32 = 19;

/// Bit width of each packed `Length` unit tag inside `LayoutStyle::length_tags`.
pub(crate) const LENGTH_TAG_BITS: u32 = 3;

/// Three-bit mask extracting one `Length` unit tag from `LayoutStyle::length_tags`.
pub(crate) const LENGTH_TAG_MASK: u32 = 0x7;

/// Packed `Length` slot index for `flex_basis`.
pub(crate) const LENGTH_SLOT_FLEX_BASIS: usize = 0;

/// Packed `Length` slot index for `width`.
pub(crate) const LENGTH_SLOT_WIDTH: usize = 1;

/// Packed `Length` slot index for `height`.
pub(crate) const LENGTH_SLOT_HEIGHT: usize = 2;

/// Packed `Length` slot index for `min_width`.
pub(crate) const LENGTH_SLOT_MIN_WIDTH: usize = 3;

/// Packed `Length` slot index for `min_height`.
pub(crate) const LENGTH_SLOT_MIN_HEIGHT: usize = 4;

/// Packed `Length` slot index for `max_width`.
pub(crate) const LENGTH_SLOT_MAX_WIDTH: usize = 5;

/// Packed `Length` slot index for `max_height`.
pub(crate) const LENGTH_SLOT_MAX_HEIGHT: usize = 6;

/// Bit shift of the 12-bit interned `GridTrackTemplate` identifier inside `LayoutStyle::flags`.
pub(crate) const LAYOUT_GRID_TEMPLATE_SHIFT: u32 = 20;

/// Twelve-bit mask extracting the interned `GridTrackTemplate` identifier from `LayoutStyle::flags`.
pub(crate) const LAYOUT_GRID_TEMPLATE_MASK: u32 = 0xFFF;

/// Maximum number of distinct interned `GridTrackTemplate` entries addressable by a 12-bit identifier.
pub(crate) const GRID_TEMPLATE_CACHE_CAPACITY: usize = 4095;

/// Minimum width floor in logical pixels assigned to `GridTrack::Auto` tracks when resolving templates.
pub(crate) const GRID_DEFAULT_AUTO_MIN_PX: f32 = 40.0;

/// Keyword token selecting an intrinsic auto-sized CSS Grid track.
pub(crate) const GRID_TRACK_TOKEN_AUTO: &str = "auto";

/// Function prefix selecting a clamped `minmax(min, max)` CSS Grid track.
pub(crate) const GRID_TRACK_PREFIX_MINMAX: &str = "minmax(";

/// Function prefix expanding a `repeat(count, track)` CSS Grid track expression.
pub(crate) const GRID_TRACK_PREFIX_REPEAT: &str = "repeat(";

/// Unit suffix identifying fixed logical-pixel CSS Grid tracks.
pub(crate) const GRID_TRACK_SUFFIX_PX: &str = "px";

/// Unit suffix identifying fractional free-space CSS Grid tracks.
pub(crate) const GRID_TRACK_SUFFIX_FR: &str = "fr";
