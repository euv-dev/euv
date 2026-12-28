use super::*;

/// Measured baseline-relative bounding metrics for one `MathNode`.
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct MathBoxMetrics {
    /// Total horizontal advance width in logical pixels.
    #[get(type(copy))]
    pub(crate) width: f32,
    /// Height above the math baseline in logical pixels.
    #[get(type(copy))]
    pub(crate) ascent: f32,
    /// Depth below the math baseline in logical pixels.
    #[get(type(copy))]
    pub(crate) descent: f32,
}

/// Positioned bounding rectangle emitted for each laid-out math glyph run or vector rule.
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct MathPaintBox {
    /// Logical rectangle in canvas coordinates.
    #[get(type(copy))]
    pub(crate) rect: Rect,
    /// `true` when this primitive is a structural rule/bracket stroke rather than text content.
    #[get(type(copy))]
    pub(crate) is_rule: bool,
}

/// Native vector LaTeX math canvas component rendering `MathNode` ASTs across all 34 themes.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvMathCanvas {
    /// Raw LaTeX mathematical expression.
    pub(crate) expression: String,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// When `true`, renders inside a centered display math surface card; otherwise compact inline sizing.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(default = true)]
    pub(crate) display_mode: bool,
    /// Base logical font size (`<= 0.0` selects display or inline default).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) font_size: f32,
    /// Optional style overrides merged onto the outer container (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}
