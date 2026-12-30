/// Default logical font size for display math expressions.
pub(crate) const MATH_DEFAULT_DISPLAY_FONT_SIZE: f32 = 16.0;
/// Default logical font size for inline math expressions.
pub(crate) const MATH_DEFAULT_INLINE_FONT_SIZE: f32 = 14.0;
/// Minimum clamped font size for deeply nested scripts and fractions.
pub(crate) const MATH_MIN_FONT_SIZE: f32 = 9.0;
/// Script font scale multiplier relative to parent font size.
pub(crate) const MATH_SCRIPT_SCALE: f32 = 0.72;
/// Fraction child font scale multiplier relative to parent font size.
pub(crate) const MATH_FRAC_SCALE: f32 = 0.88;
/// Large operator glyph scale multiplier relative to base font size.
pub(crate) const MATH_BIG_OP_SCALE: f32 = 1.45;
/// Vertical axis offset ratio from baseline to fraction bar center.
pub(crate) const MATH_AXIS_RATIO: f32 = 0.30;
/// Average glyph advance ratio relative to font size for deterministic measurement.
pub(crate) const MATH_CHAR_WIDTH_RATIO: f32 = 0.58;
/// Wide glyph advance ratio for Greek/operator symbols.
pub(crate) const MATH_WIDE_CHAR_WIDTH_RATIO: f32 = 0.78;
/// Baseline ascent ratio relative to font size.
pub(crate) const MATH_ASCENT_RATIO: f32 = 0.82;
/// Baseline descent ratio relative to font size.
pub(crate) const MATH_DESCENT_RATIO: f32 = 0.24;
/// Horizontal padding on either side of a fraction vinculum bar.
pub(crate) const MATH_FRAC_PAD_X: f32 = 4.0;
/// Vertical clearance between fraction bar and numerator or denominator.
pub(crate) const MATH_FRAC_GAP_Y: f32 = 3.0;
/// Stroke thickness for fraction bars, radical strokes, and matrix brackets.
pub(crate) const MATH_RULE_THICKNESS: f32 = 1.35;
/// Horizontal width reserved for the radical hook and rise stroke.
pub(crate) const MATH_SQRT_HOOK_WIDTH: f32 = 12.0;
/// Top clearance between radical overbar and radicand top.
pub(crate) const MATH_SQRT_TOP_GAP: f32 = 3.0;
/// Right overhang past the radicand for the radical overbar.
pub(crate) const MATH_SQRT_END_PAD: f32 = 3.0;
/// Horizontal spacing between adjacent group children.
pub(crate) const MATH_GROUP_GAP: f32 = 2.0;
/// Horizontal gap between base atom and its scripts.
pub(crate) const MATH_SCRIPT_GAP_X: f32 = 1.5;
/// Minimum vertical separation between simultaneous superscript and subscript boxes.
pub(crate) const MATH_SCRIPT_GAP_Y: f32 = 2.0;
/// Horizontal gap between matrix columns.
pub(crate) const MATH_MATRIX_COL_GAP: f32 = 12.0;
/// Vertical gap between matrix rows.
pub(crate) const MATH_MATRIX_ROW_GAP: f32 = 6.0;
/// Width of one vector matrix or delimiter bracket glyph.
pub(crate) const MATH_BRACKET_WIDTH: f32 = 8.0;
/// Padding around vector canvas display math expressions.
pub(crate) const MATH_CANVAS_PAD_X: f32 = 14.0;
/// Vertical padding around vector canvas display math expressions.
pub(crate) const MATH_CANVAS_PAD_Y: f32 = 12.0;
/// Maximum logical viewport height in pixels for scrollable display math blocks.
pub(crate) const MATH_DISPLAY_MAX_HEIGHT: f32 = 320.0;
/// Accessible fallback label prefix for math canvas nodes.
pub(crate) const MATH_A11Y_PREFIX: &str = "Math expression: ";
/// Command name for standard fractions.
pub(crate) const MATH_CMD_FRAC: &str = "frac";
/// Command name for display-style fractions.
pub(crate) const MATH_CMD_DFRAC: &str = "dfrac";
/// Command name for text-style fractions.
pub(crate) const MATH_CMD_TFRAC: &str = "tfrac";
/// Command name for square and nth roots.
pub(crate) const MATH_CMD_SQRT: &str = "sqrt";
/// Command name opening a LaTeX environment.
pub(crate) const MATH_CMD_BEGIN: &str = "begin";
/// Command name closing a LaTeX environment.
pub(crate) const MATH_CMD_END: &str = "end";
/// Command name opening a scaled delimiter.
pub(crate) const MATH_CMD_LEFT: &str = "left";
/// Command name closing a scaled delimiter.
pub(crate) const MATH_CMD_RIGHT: &str = "right";
/// Command name for upright text runs.
pub(crate) const MATH_CMD_TEXT: &str = "text";
/// Command name for roman math runs.
pub(crate) const MATH_CMD_MATHRM: &str = "mathrm";
/// Command name for bold math runs.
pub(crate) const MATH_CMD_MATHBF: &str = "mathbf";
/// Command name for custom operator names.
pub(crate) const MATH_CMD_OPERATORNAME: &str = "operatorname";
/// Command name for blackboard bold symbols.
pub(crate) const MATH_CMD_MATHBB: &str = "mathbb";
/// Command name for summation operator.
pub(crate) const MATH_CMD_SUM: &str = "sum";
/// Command name for integral operator.
pub(crate) const MATH_CMD_INT: &str = "int";
/// Command name for double integral operator.
pub(crate) const MATH_CMD_IINT: &str = "iint";
/// Command name for contour integral operator.
pub(crate) const MATH_CMD_OINT: &str = "oint";
/// Command name for product operator.
pub(crate) const MATH_CMD_PROD: &str = "prod";
/// Command name for limit operator.
pub(crate) const MATH_CMD_LIM: &str = "lim";
/// Environment name for parenthesized matrices.
pub(crate) const MATH_ENV_PMATRIX: &str = "pmatrix";
/// Environment name for bracketed matrices.
pub(crate) const MATH_ENV_BMATRIX: &str = "bmatrix";
/// Environment name for braced matrices.
pub(crate) const MATH_ENV_BRACE_MATRIX: &str = "Bmatrix";
/// Environment name for vertical-bar determinant matrices.
pub(crate) const MATH_ENV_VMATRIX: &str = "vmatrix";
/// Environment name for double-bar norm matrices.
pub(crate) const MATH_ENV_DOUBLE_VMATRIX: &str = "Vmatrix";
/// Environment name for piecewise cases.
pub(crate) const MATH_ENV_CASES: &str = "cases";
/// Rendered glyph for summation operator.
pub(crate) const MATH_GLYPH_SUM: &str = "\u{2211}";
/// Rendered glyph for single integral operator.
pub(crate) const MATH_GLYPH_INT: &str = "\u{222B}";
/// Rendered glyph for double integral operator.
pub(crate) const MATH_GLYPH_IINT: &str = "\u{222C}";
/// Rendered glyph for contour integral operator.
pub(crate) const MATH_GLYPH_OINT: &str = "\u{222E}";
/// Rendered glyph for product operator.
pub(crate) const MATH_GLYPH_PROD: &str = "\u{220F}";
/// Rendered label for limit operator.
pub(crate) const MATH_GLYPH_LIM: &str = "lim";
/// LaTeX command to Unicode symbol lookup table.
pub(crate) const MATH_SYMBOL_TABLE: &[(&str, &str)] = &[
    ("alpha", "\u{03B1}"),
    ("beta", "\u{03B2}"),
    ("gamma", "\u{03B3}"),
    ("delta", "\u{03B4}"),
    ("epsilon", "\u{03B5}"),
    ("varepsilon", "\u{03B5}"),
    ("zeta", "\u{03B6}"),
    ("eta", "\u{03B7}"),
    ("theta", "\u{03B8}"),
    ("vartheta", "\u{03D1}"),
    ("iota", "\u{03B9}"),
    ("kappa", "\u{03BA}"),
    ("lambda", "\u{03BB}"),
    ("mu", "\u{03BC}"),
    ("nu", "\u{03BD}"),
    ("xi", "\u{03BE}"),
    ("pi", "\u{03C0}"),
    ("rho", "\u{03C1}"),
    ("varrho", "\u{03F1}"),
    ("sigma", "\u{03C3}"),
    ("tau", "\u{03C4}"),
    ("upsilon", "\u{03C5}"),
    ("phi", "\u{03D5}"),
    ("varphi", "\u{03C6}"),
    ("chi", "\u{03C7}"),
    ("psi", "\u{03C8}"),
    ("omega", "\u{03C9}"),
    ("Gamma", "\u{0393}"),
    ("Delta", "\u{0394}"),
    ("Theta", "\u{0398}"),
    ("Lambda", "\u{039B}"),
    ("Xi", "\u{039E}"),
    ("Pi", "\u{03A0}"),
    ("Sigma", "\u{03A3}"),
    ("Upsilon", "\u{03A5}"),
    ("Phi", "\u{03A6}"),
    ("Psi", "\u{03A8}"),
    ("Omega", "\u{03A9}"),
    ("infty", "\u{221E}"),
    ("partial", "\u{2202}"),
    ("nabla", "\u{2207}"),
    ("pm", "\u{00B1}"),
    ("mp", "\u{2213}"),
    ("le", "\u{2264}"),
    ("leq", "\u{2264}"),
    ("ge", "\u{2265}"),
    ("geq", "\u{2265}"),
    ("ne", "\u{2260}"),
    ("neq", "\u{2260}"),
    ("approx", "\u{2248}"),
    ("equiv", "\u{2261}"),
    ("sim", "\u{223C}"),
    ("propto", "\u{221D}"),
    ("to", "\u{2192}"),
    ("rightarrow", "\u{2192}"),
    ("leftarrow", "\u{2190}"),
    ("leftrightarrow", "\u{2194}"),
    ("Rightarrow", "\u{21D2}"),
    ("Leftarrow", "\u{21D0}"),
    ("Leftrightarrow", "\u{21D4}"),
    ("mapsto", "\u{21A6}"),
    ("in", "\u{2208}"),
    ("notin", "\u{2209}"),
    ("subset", "\u{2282}"),
    ("subseteq", "\u{2286}"),
    ("supset", "\u{2283}"),
    ("supseteq", "\u{2287}"),
    ("cup", "\u{222A}"),
    ("cap", "\u{2229}"),
    ("emptyset", "\u{2205}"),
    ("varnothing", "\u{2205}"),
    ("forall", "\u{2200}"),
    ("exists", "\u{2203}"),
    ("neg", "\u{00AC}"),
    ("land", "\u{2227}"),
    ("lor", "\u{2228}"),
    ("times", "\u{00D7}"),
    ("cdot", "\u{00B7}"),
    ("div", "\u{00F7}"),
    ("circ", "\u{2218}"),
    ("otimes", "\u{2297}"),
    ("oplus", "\u{2295}"),
    ("dots", "\u{2026}"),
    ("cdots", "\u{22EF}"),
    ("ldots", "\u{2026}"),
    ("hbar", "\u{210F}"),
    ("ell", "\u{2113}"),
    ("angle", "\u{2220}"),
    ("perp", "\u{22A5}"),
    ("parallel", "\u{2225}"),
    ("triangle", "\u{25B3}"),
    ("quad", "  "),
    ("qquad", "    "),
];
/// Standard upright mathematical function names rendered without italics.
pub(crate) const MATH_NAMED_FUNCS: &[&str] = &[
    "sin", "cos", "tan", "sec", "csc", "cot", "arcsin", "arccos", "arctan", "sinh", "cosh", "tanh",
    "log", "ln", "exp", "max", "min", "sup", "inf", "det", "arg", "dim", "ker", "gcd",
];
/// Blackboard bold uppercase letter mapping table.
pub(crate) const MATH_BLACKBOARD_TABLE: &[(&str, &str)] = &[
    ("R", "\u{211D}"),
    ("N", "\u{2115}"),
    ("Z", "\u{2124}"),
    ("Q", "\u{211A}"),
    ("C", "\u{2102}"),
    ("E", "\u{1D53C}"),
    ("P", "\u{2119}"),
];
