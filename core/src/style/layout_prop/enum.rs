/// Box display mode determining how a node lays out its children.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Display {
    /// Flexbox container layout (default for cross-platform consistency).
    #[default]
    Flex,
    /// Vertical block flow layout.
    Block,
    /// Multi-column CSS Grid-like layout.
    Grid,
    /// Node is omitted from layout and painting.
    None,
}

/// Positioning strategy relative to parent or viewport.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Position {
    /// Normal flow participation with optional offset.
    #[default]
    Relative,
    /// Positioned relative to the nearest non-static ancestor.
    Absolute,
    /// Positioned relative to the root viewport.
    Fixed,
    /// Normal flow participation clamped to ancestor scroll container edges while scrolled.
    Sticky,
}

/// Main-axis direction for flex containers.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum FlexDirection {
    /// Left-to-right horizontal row.
    #[default]
    Row,
    /// Top-to-bottom vertical column.
    Column,
    /// Right-to-left horizontal row.
    RowReverse,
    /// Bottom-to-top vertical column.
    ColumnReverse,
}

/// Line wrapping behavior for flex containers.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum FlexWrap {
    /// Keep all children on a single line.
    #[default]
    NoWrap,
    /// Wrap overflowing children onto subsequent lines.
    Wrap,
}

/// Main-axis alignment inside a flex or grid container.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum JustifyContent {
    /// Pack items at the start of the main axis.
    #[default]
    Start,
    /// Center items along the main axis.
    Center,
    /// Pack items at the end of the main axis.
    End,
    /// Distribute space evenly between items.
    SpaceBetween,
    /// Distribute space around each item.
    SpaceAround,
    /// Distribute equal space between items and edges.
    SpaceEvenly,
}

/// Cross-axis alignment inside a flex or grid container.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum AlignItems {
    /// Stretch items to fill cross-axis extent.
    #[default]
    Stretch,
    /// Align items at cross-axis start.
    Start,
    /// Center items along cross axis.
    Center,
    /// Align items at cross-axis end.
    End,
    /// Align items along their first text baseline across the cross axis.
    Baseline,
}

/// Per-item cross-axis alignment override.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum AlignSelf {
    /// Inherit alignment from parent container.
    #[default]
    Auto,
    /// Stretch across the cross axis.
    Stretch,
    /// Align at cross-axis start.
    Start,
    /// Center on the cross axis.
    Center,
    /// Align at cross-axis end.
    End,
    /// Align this item along its first text baseline across the cross axis.
    Baseline,
}

/// Horizontal writing and layout progression direction (`Ltr` or automatic `Rtl` mirroring).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum LayoutDirection {
    /// Left-to-right progression (Latin, CJK, Cyrillic).
    #[default]
    Ltr,
    /// Right-to-left progression (Arabic, Hebrew, Persian, Urdu) mirroring Flex rows and Grid columns automatically.
    Rtl,
}

/// Overflow clipping and scrolling behavior.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Overflow {
    /// Content may render outside box bounds.
    #[default]
    Visible,
    /// Content outside box bounds is clipped.
    Hidden,
    /// Content outside box bounds is clipped and scrollable.
    Scroll,
}

/// Responsive layout breakpoint class unified across all target platforms.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Breakpoint {
    /// Compact viewport (`< 768px`, phones and narrow split-views).
    Compact,
    /// Medium viewport (`768px..1024px`, tablets / iPadOS portrait).
    Medium,
    /// Expanded viewport (`>= 1024px`, desktops and iPadOS landscape).
    #[default]
    Expanded,
}

/// Sizing specification for a single explicit CSS Grid column track.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum GridTrack {
    /// Fixed width in logical pixels (clamped to `>= 0.0`).
    Fixed(f32),
    /// Flexible share of remaining free space (`fr`, clamped to `>= 0.0`).
    Fr(f32),
    /// Clamped track sizing with minimum logical pixels and either maximum pixels (`>= 0.0`) or `1fr` when negative sentinel is omitted; `MinMax(min_px, max_fr)` resolves a flexible track with minimum floor `min_px` and flex weight `max_fr` when `max_fr <= 0.0` falls back to fixed `min_px`, or use `MinMaxPx` via `MinMax`.
    MinMax(f32, f32),
    /// Clamped pixel range `[min_px, max_px]` with `min_px` floor and `max_px` ceiling.
    MinMaxPx(f32, f32),
    /// Intrinsic auto track taking an equal share of remaining space with a minimum readability floor.
    #[default]
    Auto,
}
