use super::*;

/// Named (optionally parameterized) style constructor function definition inside `style!`.
pub(crate) struct StyleDef {
    /// Visibility (`pub`, `pub(crate)`, or private).
    pub(crate) vis: Visibility,
    /// Generated function name.
    pub(crate) name: Ident,
    /// Optional function parameters (`pill_style(background: Color, radius: f32) { ... }`).
    pub(crate) params: Vec<FnArg>,
    /// Ordered newline-separated typed style expressions.
    pub(crate) stmts: Vec<Expr>,
}

/// Single `vis [const] NAME: Type = expr;` design token definition.
pub(crate) struct DesignTokenEntry {
    /// Visibility modifier.
    pub(crate) vis: Visibility,
    /// Constant name.
    pub(crate) name: Ident,
    /// Explicit token type.
    pub(crate) ty: Type,
    /// Constant initializer expression.
    pub(crate) value: Expr,
}

/// Collection of `DesignTokenEntry` definitions inside `var! { ... }`.
pub(crate) struct DesignTokenBlockInput {
    /// Parsed design token entries.
    pub(crate) entries: Vec<DesignTokenEntry>,
}
