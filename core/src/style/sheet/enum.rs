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

/// Typed non-negative flex grow/shrink factor for `Flex::Grow` and `Flex::Shrink`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum FlexFactor {
    /// Zero flex factor (`0.0`).
    #[default]
    None,
    /// Unit flex factor (`1.0`).
    One,
    /// Explicit non-negative flex factor.
    Number(f32),
}

/// Typed opacity factor for `Paint::Opacity`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Opacity {
    /// Fully transparent (`0.0`).
    Transparent,
    /// Fully opaque (`1.0`).
    #[default]
    Opaque,
    /// Explicit unit alpha in `[0.0, 1.0]`.
    Number(f32),
    /// Percentage opacity in `[0.0, 100.0]`.
    Percent(f32),
}

/// Typed line-height multiplier for `Text::LineHeight`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum LineHeight {
    /// Standard readable line height (`1.4`).
    #[default]
    Normal,
    /// Compact heading line height (`1.2`).
    Tight,
    /// Spacious body line height (`1.6`).
    Relaxed,
    /// Explicit line-height multiplier relative to font size (`>= 0.5`).
    Number(f32),
}

/// Typed positive `width / height` aspect ratio for `Aspect::Ratio`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Ratio {
    /// Square `1:1` aspect ratio.
    #[default]
    Square,
    /// Widescreen `16:9` aspect ratio.
    Wide,
    /// Classic `4:3` aspect ratio.
    Classic,
    /// Explicit positive `width / height` ratio value.
    Number(f32),
    /// Explicit positive `(width, height)` ratio pair.
    Fraction(f32, f32),
}

/// Typed stacking layer order for `Layout::ZIndex`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ZIndex {
    /// Default base layer (`0`).
    #[default]
    Base,
    /// Explicit stacking order layer.
    Layer(i32),
}

/// Typed grid column track specification for `Layout::GridColumns`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum GridTracks {
    /// Single column track (`1`).
    #[default]
    Single,
    /// Explicit equal-width column track count (clamped to at least `1`).
    Count(u16),
    /// Interned heterogeneous `GridTrackTemplate` identifier supporting `px`, `fr`, `minmax`, and `auto` tracks.
    Template(u16),
}

/// Typed grid column span specification for `Layout::GridSpan`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum GridSpan {
    /// Occupies a single grid column (`1`).
    #[default]
    Single,
    /// Spans the specified number of adjacent columns (clamped to at least `1`).
    Columns(u16),
}

/// Typed boolean switch enum for declarative style flags.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Toggle {
    /// Disabled state (`false`).
    #[default]
    Off,
    /// Enabled state (`true`).
    On,
}

/// Horizontal box dimension domain rules (`Width::Size`, `Width::Min`, `Width::Max`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Width {
    /// Target box width length.
    Size(Length),
    /// Minimum box width constraint.
    Min(Length),
    /// Maximum box width constraint.
    Max(Length),
}

/// Vertical box dimension domain rules (`Height::Size`, `Height::Min`, `Height::Max`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Height {
    /// Target box height length.
    Size(Length),
    /// Minimum box height constraint.
    Min(Length),
    /// Maximum box height constraint.
    Max(Length),
}

/// Aspect-ratio box domain rules (`Aspect::Ratio`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Aspect {
    /// Explicit positive `width / height` aspect ratio.
    Ratio(Ratio),
}

/// Flexbox layout domain rules for declarative `style!` and `Style::apply`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Flex {
    /// Main-axis container direction (`FlexDirection`).
    Direction(FlexDirection),
    /// Line wrapping mode (`FlexWrap`).
    Wrap(FlexWrap),
    /// Cross-axis alignment for container children (`AlignItems`).
    AlignItems(AlignItems),
    /// Per-item cross-axis alignment override (`AlignSelf`).
    AlignSelf(AlignSelf),
    /// Main-axis alignment inside a flex or grid container (`JustifyContent`).
    JustifyContent(JustifyContent),
    /// Non-negative flex grow factor (`FlexFactor`).
    Grow(FlexFactor),
    /// Non-negative flex shrink factor (`FlexFactor`).
    Shrink(FlexFactor),
    /// Initial flex main-axis basis length (`Length`).
    Basis(Length),
}

/// Box layout, positioning, stacking, grid, and transform domain rules for `style!` and `Style::apply`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Layout {
    /// Box display mode (`Display`).
    Display(Display),
    /// Positioning strategy (`Position`).
    Position(Position),
    /// Overflow clipping and scrolling behavior (`Overflow`).
    Overflow(Overflow),
    /// Stacking order layer for painting and hit-testing (`ZIndex`).
    ZIndex(ZIndex),
    /// Grid column tracks configuring `Display::Grid` (`GridTracks`).
    GridColumns(GridTracks),
    /// Grid column span for an item inside a `Display::Grid` container (`GridSpan`).
    GridSpan(GridSpan),
    /// 2D paint-time affine transform (`Transform2D`).
    Transform(Transform2D),
}

/// Spacing, gap, and positioned inset domain rules for `style!` and `Style::apply`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Space {
    /// Inner box padding edges (`Edges`).
    Padding(Edges),
    /// Outer box margin edges (`Edges`).
    Margin(Edges),
    /// Uniform row and column gap (`Length`).
    Gap(Length),
    /// Vertical row gap (`Length`).
    RowGap(Length),
    /// Horizontal column gap (`Length`).
    ColumnGap(Length),
    /// Positioned `(top, right, bottom, left)` edge offsets (`Inset`).
    Inset(Inset),
}

/// Visual paint, fill, border, radius, shadow, and opacity domain rules for `style!` and `Style::apply`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Paint {
    /// Solid background fill color (`Color`).
    Background(Color),
    /// Two-stop linear gradient background fill (`LinearGradient`).
    Gradient(LinearGradient),
    /// Border stroke width and color (`Border`).
    Border(Border),
    /// Focus-ring stroke width and color drawn outside layout bounds (`Border`).
    FocusRing(Border),
    /// Uniform corner radius (`Length`).
    Radius(Length),
    /// Per-corner border radii in logical pixels (`CornerRadius`).
    CornerRadius(CornerRadius),
    /// Box drop shadow specification (`Shadow`).
    Shadow(Shadow),
    /// Visual opacity factor (`Opacity`).
    Opacity(Opacity),
}

/// Typography and text-selection domain rules for `style!` and `Style::apply`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Text {
    /// Foreground glyph color (`Color`).
    Color(Color),
    /// Font size (`Length`).
    Size(Length),
    /// Font weight classification (`FontWeight`).
    Weight(FontWeight),
    /// Semantic font family category (`FontFamily`).
    Family(FontFamily),
    /// Horizontal text alignment within the layout box (`TextAlign`).
    Align(TextAlign),
    /// Line wrapping or truncation strategy (`TextOverflow`).
    Overflow(TextOverflow),
    /// Line-height multiplier relative to font size (`LineHeight`).
    LineHeight(LineHeight),
    /// Extra inter-glyph letter spacing (`Length`).
    LetterSpacing(Length),
    /// Whether italic slant is enabled (`Toggle`).
    Italic(Toggle),
    /// Whether underline decoration is enabled (`Toggle`).
    Underline(Toggle),
    /// Whether strikethrough decoration is enabled (`Toggle`).
    Strikethrough(Toggle),
    /// Whether interactive text selection is enabled (`Toggle`).
    Selectable(Toggle),
    /// Explicit text selection and clipboard copy mode (`TextSelectMode`).
    SelectMode(TextSelectMode),
    /// Highlight tint color for selected text ranges (`Color`).
    SelectionColor(Color),
}

/// Pointer, cursor, and event/scroll propagation domain rules for `style!` and `Style::apply`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Interact {
    /// Pointer cursor icon hint (`CursorIcon`).
    Cursor(CursorIcon),
    /// Pointer hit-testing participation policy (`PointerEvents`).
    PointerEvents(PointerEvents),
    /// Whether scroll-delta propagation to ancestor containers is blocked (`Toggle`).
    StopScroll(Toggle),
    /// Whether pointer/click event bubbling to ancestor handlers is blocked (`Toggle`).
    StopEvent(Toggle),
}
