use super::*;

/// Complete compiled style value combining layout, paint, and typography with zero heap allocations.
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct Style {
    /// Layout geometry properties.
    #[get(type(copy))]
    pub(crate) layout: LayoutStyle,
    /// Visual paint properties.
    #[get(type(copy))]
    pub(crate) paint: PaintStyle,
    /// Typography properties.
    #[get(type(copy))]
    pub(crate) text: TextStyle,
}

/// Responsive style bundle resolving deterministically for compact, medium, and expanded viewports.
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct ResponsiveStyle {
    /// Base style applied across all breakpoints.
    #[get(type(copy))]
    pub(crate) base: Style,
    /// Optional style override when viewport is `Breakpoint::Compact`.
    #[new(skip)]
    #[get(skip)]
    pub(crate) compact: Option<Style>,
    /// Optional style override when viewport is `Breakpoint::Medium`.
    #[new(skip)]
    #[get(skip)]
    pub(crate) medium: Option<Style>,
}

/// Keyless `style!` property wrapper setting layout box width.
#[repr(transparent)]
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct Width {
    /// Target box width length.
    #[get(type(copy))]
    pub(crate) value: Length,
}

/// Keyless `style!` property wrapper setting layout box height.
#[repr(transparent)]
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct Height {
    /// Target box height length.
    #[get(type(copy))]
    pub(crate) value: Length,
}

/// Keyless `style!` property wrapper setting minimum layout width constraint.
#[repr(transparent)]
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct MinWidth {
    /// Minimum box width constraint.
    #[get(type(copy))]
    pub(crate) value: Length,
}

/// Keyless `style!` property wrapper setting minimum layout height constraint.
#[repr(transparent)]
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct MinHeight {
    /// Minimum box height constraint.
    #[get(type(copy))]
    pub(crate) value: Length,
}

/// Keyless `style!` property wrapper setting maximum layout width constraint.
#[repr(transparent)]
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct MaxWidth {
    /// Maximum box width constraint.
    #[get(type(copy))]
    pub(crate) value: Length,
}

/// Keyless `style!` property wrapper setting maximum layout height constraint.
#[repr(transparent)]
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct MaxHeight {
    /// Maximum box height constraint.
    #[get(type(copy))]
    pub(crate) value: Length,
}

/// Keyless `style!` property wrapper setting initial flex main-axis basis length.
#[repr(transparent)]
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct FlexBasis {
    /// Initial flex main-axis basis length.
    #[get(type(copy))]
    pub(crate) value: Length,
}

/// Keyless `style!` property wrapper setting explicit `width / height` aspect ratio.
#[repr(transparent)]
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct AspectRatio {
    /// Positive `width / height` ratio.
    #[get(type(copy))]
    pub(crate) value: f32,
}

/// Keyless `style!` property wrapper setting inner box padding edges.
#[repr(transparent)]
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct Padding {
    /// Inner box padding edges.
    #[get(type(copy))]
    pub(crate) value: Edges,
}

/// Keyless `style!` property wrapper setting outer box margin edges.
#[repr(transparent)]
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct Margin {
    /// Outer box margin edges.
    #[get(type(copy))]
    pub(crate) value: Edges,
}

/// Keyless `style!` property wrapper setting uniform row and column gap in logical pixels.
#[repr(transparent)]
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct Gap {
    /// Uniform row and column gap in logical pixels.
    #[get(type(copy))]
    pub(crate) value: f32,
}

/// Keyless `style!` property wrapper setting vertical row gap in logical pixels.
#[repr(transparent)]
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct RowGap {
    /// Vertical row gap in logical pixels.
    #[get(type(copy))]
    pub(crate) value: f32,
}

/// Keyless `style!` property wrapper setting horizontal column gap in logical pixels.
#[repr(transparent)]
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct ColumnGap {
    /// Horizontal column gap in logical pixels.
    #[get(type(copy))]
    pub(crate) value: f32,
}

/// Keyless `style!` property wrapper setting flex grow factor.
#[repr(transparent)]
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct FlexGrow {
    /// Non-negative flex grow factor.
    #[get(type(copy))]
    pub(crate) value: f32,
}

/// Keyless `style!` property wrapper setting flex shrink factor.
#[repr(transparent)]
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct FlexShrink {
    /// Non-negative flex shrink factor.
    #[get(type(copy))]
    pub(crate) value: f32,
}

/// Keyless `style!` property wrapper setting stacking order `z_index`.
#[repr(transparent)]
#[derive(Clone, Copy, Data, Debug, Default, Eq, Hash, New, PartialEq)]
pub struct ZIndex {
    /// Stacking order index.
    #[get(type(copy))]
    pub(crate) value: i32,
}

/// Keyless `style!` property wrapper configuring `Display::Grid` with equal-width column count.
#[repr(transparent)]
#[derive(Clone, Copy, Data, Debug, Default, Eq, Hash, New, PartialEq)]
pub struct GridColumns {
    /// Equal-width grid column count.
    #[get(type(copy))]
    pub(crate) value: u16,
}

/// Keyless `style!` property wrapper setting `(top, right, bottom, left)` positioned offsets.
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct Inset {
    /// Optional top positioned offset in logical pixels.
    #[get(type(copy))]
    pub(crate) top: Option<f32>,
    /// Optional right positioned offset in logical pixels.
    #[get(type(copy))]
    pub(crate) right: Option<f32>,
    /// Optional bottom positioned offset in logical pixels.
    #[get(type(copy))]
    pub(crate) bottom: Option<f32>,
    /// Optional left positioned offset in logical pixels.
    #[get(type(copy))]
    pub(crate) left: Option<f32>,
}

/// Keyless `style!` property wrapper setting solid background fill color.
#[repr(transparent)]
#[derive(Clone, Copy, Data, Debug, Default, Eq, Hash, New, PartialEq)]
pub struct Background {
    /// Solid background fill color.
    #[get(type(copy))]
    pub(crate) value: Color,
}

/// Keyless `style!` property wrapper setting uniform corner radius in logical pixels.
#[repr(transparent)]
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct Radius {
    /// Uniform corner radius in logical pixels.
    #[get(type(copy))]
    pub(crate) value: f32,
}

/// Keyless `style!` property wrapper setting focus-ring stroke width and color.
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct FocusRing {
    /// Focus-ring stroke width in logical pixels.
    #[get(type(copy))]
    pub(crate) width: f32,
    /// Focus-ring stroke color.
    #[get(type(copy))]
    pub(crate) color: Color,
}

/// Keyless `style!` property wrapper setting visual opacity in `[0.0, 1.0]`.
#[repr(transparent)]
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct Opacity {
    /// Visual opacity factor in `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) value: f32,
}

/// Keyless `style!` property wrapper controlling scroll-delta propagation blocking.
#[repr(transparent)]
#[derive(Clone, Copy, Data, Debug, Default, Eq, Hash, New, PartialEq)]
pub struct StopScrollPropagation {
    /// Whether scroll-delta propagation to ancestor containers is blocked.
    #[get(type(copy))]
    pub(crate) value: bool,
}

/// Keyless `style!` property wrapper controlling pointer/click event bubbling blocking.
#[repr(transparent)]
#[derive(Clone, Copy, Data, Debug, Default, Eq, Hash, New, PartialEq)]
pub struct StopEventPropagation {
    /// Whether pointer/click event bubbling to ancestor handlers is blocked.
    #[get(type(copy))]
    pub(crate) value: bool,
}

/// Keyless `style!` property wrapper setting foreground text color.
#[repr(transparent)]
#[derive(Clone, Copy, Data, Debug, Default, Eq, Hash, New, PartialEq)]
pub struct TextColor {
    /// Foreground text color.
    #[get(type(copy))]
    pub(crate) value: Color,
}

/// Keyless `style!` property wrapper setting font size in logical pixels.
#[repr(transparent)]
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct FontSize {
    /// Font size in logical pixels.
    #[get(type(copy))]
    pub(crate) value: f32,
}

/// Keyless `style!` property wrapper setting line-height multiplier.
#[repr(transparent)]
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct LineHeight {
    /// Line-height multiplier relative to font size.
    #[get(type(copy))]
    pub(crate) value: f32,
}

/// Keyless `style!` property wrapper setting inter-glyph letter spacing in logical pixels.
#[repr(transparent)]
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct LetterSpacing {
    /// Inter-glyph letter spacing in logical pixels.
    #[get(type(copy))]
    pub(crate) value: f32,
}

/// Keyless `style!` property wrapper enabling or disabling italic text slant.
#[repr(transparent)]
#[derive(Clone, Copy, Data, Debug, Default, Eq, Hash, New, PartialEq)]
pub struct Italic {
    /// Whether italic slant is enabled.
    #[get(type(copy))]
    pub(crate) value: bool,
}

/// Keyless `style!` property wrapper enabling or disabling text underline decoration.
#[repr(transparent)]
#[derive(Clone, Copy, Data, Debug, Default, Eq, Hash, New, PartialEq)]
pub struct Underline {
    /// Whether text underline decoration is enabled.
    #[get(type(copy))]
    pub(crate) value: bool,
}

/// Keyless `style!` property wrapper enabling or disabling text strikethrough decoration.
#[repr(transparent)]
#[derive(Clone, Copy, Data, Debug, Default, Eq, Hash, New, PartialEq)]
pub struct Strikethrough {
    /// Whether text strikethrough decoration is enabled.
    #[get(type(copy))]
    pub(crate) value: bool,
}

/// Keyless `style!` property wrapper enabling or disabling interactive text selection.
#[repr(transparent)]
#[derive(Clone, Copy, Data, Debug, Default, Eq, Hash, New, PartialEq)]
pub struct Selectable {
    /// Whether interactive text selection is enabled.
    #[get(type(copy))]
    pub(crate) value: bool,
}

/// Keyless `style!` property wrapper setting text selection highlight tint color.
#[repr(transparent)]
#[derive(Clone, Copy, Data, Debug, Default, Eq, Hash, New, PartialEq)]
pub struct SelectionColor {
    /// Text selection highlight tint color.
    #[get(type(copy))]
    pub(crate) value: Color,
}
