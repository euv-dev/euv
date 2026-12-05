/// Bracket delimiter visual style for matrices and `\left...\right` groups.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum MathBracketKind {
    /// No surrounding bracket (`matrix` or `\left.`).
    #[default]
    Plain,
    /// Round parentheses `(` and `)` (`pmatrix`).
    Paren,
    /// Square brackets `[` and `]` (`bmatrix`).
    Bracket,
    /// Curly braces `{` and `}` (`Bmatrix` or `cases` left).
    Brace,
    /// Single vertical bar `|` (`vmatrix`).
    Pipe,
    /// Double vertical norm bar `||` (`Vmatrix`).
    DoublePipe,
}

/// Large mathematical operator supporting stacked upper and lower limits.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum MathOperatorKind {
    /// Summation operator (`\sum`).
    Sum,
    /// Single integral (`\int`).
    Integral,
    /// Double integral (`\iint`).
    DoubleIntegral,
    /// Contour integral (`\oint`).
    ContourIntegral,
    /// Product operator (`\prod`).
    Product,
    /// Limit operator (`\lim`).
    Limit,
}

/// Structured LaTeX mathematical expression AST laid out and drawn natively onto `DisplayList`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MathNode {
    /// Numeric literal token (e.g. `"42"`, `"3.14"`).
    Number(String),
    /// Italic mathematical variable identifier (e.g. `"x"`, `"n"`).
    Ident(String),
    /// Upright text or named function (e.g. `\text{if }`, `\sin`).
    Text(String),
    /// Greek letter, relation, or mathematical symbol (e.g. `"\u{03B1}"`, `"="`, `"\u{221E}"`).
    Symbol(String),
    /// Vertical stacked fraction with horizontal vinculum rule.
    Fraction {
        /// Centered numerator expression above the rule.
        numerator: Box<MathNode>,
        /// Centered denominator expression below the rule.
        denominator: Box<MathNode>,
    },
    /// Radical root with vector radical polyline, horizontal overbar, and optional root index.
    Sqrt {
        /// Optional nth-root index placed in the upper-left hook pocket.
        index: Option<Box<MathNode>>,
        /// Radicand expression enclosed under the overbar.
        radicand: Box<MathNode>,
    },
    /// Base atom with optional superscript and subscript positioned without overlap.
    SupSub {
        /// Base expression anchored on the math baseline.
        base: Box<MathNode>,
        /// Optional raised superscript expression.
        sup: Option<Box<MathNode>>,
        /// Optional lowered subscript expression.
        sub: Option<Box<MathNode>>,
    },
    /// Aligned 2D matrix or piecewise cases block with scaled vector brackets.
    Matrix {
        /// Left and right bracket style (`cases` draws left brace only when right is plain).
        bracket: MathBracketKind,
        /// Optional right bracket override (`None` mirrors `bracket`).
        right_bracket: Option<MathBracketKind>,
        /// Grid of row cells.
        rows: Vec<Vec<MathNode>>,
    },
    /// Large operator (`\sum`, `\int`, `\prod`, `\lim`) with centered upper and lower limits.
    Operator {
        /// Operator symbol kind.
        kind: MathOperatorKind,
        /// Optional lower bound placed beneath the operator.
        lower: Option<Box<MathNode>>,
        /// Optional upper bound placed above the operator.
        upper: Option<Box<MathNode>>,
    },
    /// Scaled pair of delimiters enclosing an inner expression (`\left(...\right)`).
    Delimiter {
        /// Opening delimiter style.
        left: MathBracketKind,
        /// Closing delimiter style.
        right: MathBracketKind,
        /// Enclosed expression.
        inner: Box<MathNode>,
    },
    /// Horizontal sequence of math nodes laid out left-to-right along a shared baseline.
    Group(Vec<MathNode>),
}
