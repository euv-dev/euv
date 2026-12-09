use super::*;

/// Color appearance mode synchronized across OS and application themes.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ThemeMode {
    /// Light surface palette.
    #[default]
    Light,
    /// Dark surface palette.
    Dark,
}

/// Flexbox layout domain rules for declarative `style!` and `Style::apply`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Flex {
    /// Main-axis container direction (`Row`, `Column`, `RowReverse`, `ColumnReverse`).
    Direction(FlexDirection),
    /// Line wrapping mode (`NoWrap`, `Wrap`).
    Wrap(FlexWrap),
    /// Cross-axis alignment for container children (`Stretch`, `Start`, `Center`, `End`).
    AlignItems(AlignItems),
    /// Per-item cross-axis alignment override (`Auto`, `Stretch`, `Start`, `Center`, `End`).
    AlignSelf(AlignSelf),
    /// Main-axis alignment inside a flex or grid container.
    JustifyContent(JustifyContent),
    /// Non-negative flex grow factor.
    Grow(f32),
    /// Non-negative flex shrink factor.
    Shrink(f32),
    /// Initial flex main-axis basis length.
    Basis(Length),
}

/// Box layout, positioning, stacking, grid, and transform domain rules for `style!` and `Style::apply`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Layout {
    /// Box display mode (`Flex`, `Block`, `Grid`, `None`).
    Display(Display),
    /// Positioning strategy (`Relative`, `Absolute`, `Fixed`).
    Position(Position),
    /// Overflow clipping and scrolling behavior (`Visible`, `Hidden`, `Scroll`).
    Overflow(Overflow),
    /// Stacking order index for painting and hit-testing.
    ZIndex(i32),
    /// Equal-width grid column count configuring `Display::Grid`.
    GridColumns(u16),
    /// 2D paint-time affine transform.
    Transform(Transform2D),
}

/// Box dimension and aspect-ratio domain rules (written as `Size::...` inside `style!` blocks).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StyleSize {
    /// Target box width length.
    Width(Length),
    /// Target box height length.
    Height(Length),
    /// Minimum box width constraint.
    MinWidth(Length),
    /// Minimum box height constraint.
    MinHeight(Length),
    /// Maximum box width constraint.
    MaxWidth(Length),
    /// Maximum box height constraint.
    MaxHeight(Length),
    /// Explicit positive `width / height` aspect ratio.
    AspectRatio(f32),
}

/// Spacing, gap, and positioned inset domain rules for `style!` and `Style::apply`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Space {
    /// Inner box padding edges.
    Padding(Edges),
    /// Outer box margin edges.
    Margin(Edges),
    /// Uniform row and column gap in logical pixels.
    Gap(f32),
    /// Vertical row gap in logical pixels.
    RowGap(f32),
    /// Horizontal column gap in logical pixels.
    ColumnGap(f32),
    /// Positioned `(top, right, bottom, left)` edge offsets.
    Inset(Inset),
}

/// Visual paint, fill, border, radius, shadow, and opacity domain rules for `style!` and `Style::apply`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Paint {
    /// Solid background fill color.
    Background(Color),
    /// Two-stop linear gradient background fill.
    Gradient(LinearGradient),
    /// Border stroke width and color.
    Border(Border),
    /// Focus-ring stroke width and color drawn outside layout bounds.
    FocusRing(Border),
    /// Uniform corner radius in logical pixels.
    Radius(f32),
    /// Per-corner border radii in logical pixels.
    CornerRadius(CornerRadius),
    /// Box drop shadow specification.
    Shadow(Shadow),
    /// Visual opacity factor clamped to `[0.0, 1.0]`.
    Opacity(f32),
}

/// Typography and text-selection domain rules for `style!` and `Style::apply`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Text {
    /// Foreground glyph color.
    Color(Color),
    /// Font size in logical pixels.
    Size(f32),
    /// Font weight classification.
    Weight(FontWeight),
    /// Semantic font family category.
    Family(FontFamily),
    /// Horizontal text alignment within the layout box.
    Align(TextAlign),
    /// Line wrapping or truncation strategy.
    Overflow(TextOverflow),
    /// Line-height multiplier relative to font size.
    LineHeight(f32),
    /// Extra inter-glyph letter spacing in logical pixels.
    LetterSpacing(f32),
    /// Whether italic slant is enabled.
    Italic(bool),
    /// Whether underline decoration is enabled.
    Underline(bool),
    /// Whether strikethrough decoration is enabled.
    Strikethrough(bool),
    /// Whether interactive text selection is enabled.
    Selectable(bool),
    /// Explicit text selection and clipboard copy mode.
    SelectMode(TextSelectMode),
    /// Highlight tint color for selected text ranges.
    SelectionColor(Color),
}

/// Pointer, cursor, and event/scroll propagation domain rules for `style!` and `Style::apply`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Interact {
    /// Pointer cursor icon hint.
    Cursor(CursorIcon),
    /// Pointer hit-testing participation policy.
    PointerEvents(PointerEvents),
    /// Whether scroll-delta propagation to ancestor containers is blocked.
    StopScroll(bool),
    /// Whether pointer/click event bubbling to ancestor handlers is blocked.
    StopEvent(bool),
}
