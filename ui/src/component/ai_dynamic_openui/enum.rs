use super::*;

/// Streaming lifecycle phase reported by [`AiDynamicStreamCompiler`].
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum AiDynamicStreamPhase {
    /// No renderable structure has arrived yet.
    #[default]
    Awaiting,
    /// Partial valid tree rendered live while tokens continue arriving.
    Streaming,
    /// Full syntactically complete specification parsed cleanly.
    Complete,
}

/// Detected source syntax tracked incrementally by [`AiDynamicStreamCompiler`].
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum AiDynamicStreamSyntax {
    /// Source syntax has not been identified yet.
    #[default]
    Unknown,
    /// Line-oriented zero-JSON OpenUI-Lang program.
    OpenUi,
    /// Standard JSON `AiDynamicSpec` document.
    Json,
}

/// Lexical token produced by the OpenUI-Lang statement tokenizer.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum AiOpenUiToken {
    /// Identifier (`root`, `Column`, `GameCanvas`, `Script`, etc.).
    Ident(String),
    /// String literal (single, double, or triple quoted).
    String(String),
    /// Numeric literal.
    Number(f64),
    /// Boolean literal.
    Bool(bool),
    /// Null literal.
    Null,
    /// Action prefix `@ActionName`.
    Action(String),
    /// `=`
    Equals,
    /// `(`
    LParen,
    /// `)`
    RParen,
    /// `[`
    LBracket,
    /// `]`
    RBracket,
    /// `{`
    LBrace,
    /// `}`
    RBrace,
    /// `,`
    Comma,
    /// `:`
    Colon,
}

/// AST expression node parsed from one OpenUI-Lang statement.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum AiOpenUiExpr {
    /// Reference to another hoisted binding.
    Ident(String),
    /// String literal.
    String(String),
    /// Numeric literal.
    Number(f64),
    /// Boolean literal.
    Bool(bool),
    /// Null literal.
    Null,
    /// Component or helper call `Name(arg1, arg2, ...)`.
    Call {
        /// Component or constructor name.
        name: String,
        /// Positional argument expressions.
        args: Vec<AiOpenUiExpr>,
    },
    /// Action expression `@Name(args...)`.
    Action {
        /// Action verb name.
        name: String,
        /// Positional action arguments.
        args: Vec<AiOpenUiExpr>,
    },
    /// Array literal `[a, b, ...]`.
    Array(Vec<AiOpenUiExpr>),
    /// Object map literal `{ k: v, ... }`.
    Object(BTreeMap<String, AiOpenUiExpr>),
}
