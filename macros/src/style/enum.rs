use super::*;

/// Top-level `style! { ... }` invocation form: either named functions or an inline `Style` expression.
pub(crate) enum StyleBlockInput {
    /// Named style constructor functions (`style! { pub fn card_box(tokens: ThemeTokens) { ... } }`).
    Defs(Vec<StyleDef>),
    /// Inline anonymous `Style` expression (`style! { Flex::AlignItems(AlignItems::Center)\n Layout::Overflow(Overflow::Hidden) }`).
    Inline(Vec<Expr>),
}
