use super::*;

/// Character-matching predicate inside the bounded pure-Rust regex engine used by code-block find.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum CodeFindRegexAtom {
    /// Matches any character except `\n`.
    Any,
    /// Matches one exact character (folded according to `match_case`).
    Literal(char),
    /// Matches ASCII/Unicode digits (`\d`) or non-digits (`\D`).
    Digit(bool),
    /// Matches word characters (`\w`: alphanumeric or `_`) or non-word (`\W`).
    Word(bool),
    /// Matches whitespace (`\s`) or non-whitespace (`\S`).
    Space(bool),
    /// Matches a bracket character class `[...]` or negated `[^...]`.
    Class {
        /// Whether the class is negated (`^`).
        negated: bool,
        /// Inclusive character ranges `(start, end)` included in the class.
        ranges: Vec<(char, char)>,
        /// Additional shorthand predicates embedded inside the class (`\d`, `\w`, `\s`).
        shorthands: Vec<CodeFindRegexAtom>,
    },
}

/// Regex expression AST node compiled for `CodeFindOptions::use_regex`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum CodeFindRegexNode {
    /// Empty sequence matching zero characters.
    Empty,
    /// Start-of-line anchor (`^`).
    LineStart,
    /// End-of-line anchor (`$`).
    LineEnd,
    /// Word boundary (`\b` when `true`, `\B` when `false`).
    WordBoundary(bool),
    /// Single character predicate.
    Atom(CodeFindRegexAtom),
    /// Concatenation of ordered sub-expressions.
    Seq(Vec<CodeFindRegexNode>),
    /// Alternation (`left | right`).
    Alt(Vec<CodeFindRegexNode>),
    /// Quantified repetition (`min..=max`, greedy or lazy).
    Repeat {
        /// Repeated inner node.
        inner: Box<CodeFindRegexNode>,
        /// Minimum required repetitions.
        min: usize,
        /// Optional inclusive maximum repetitions (`None` means unbounded).
        max: Option<usize>,
        /// `true` for lazy quantifiers (`*?`, `+?`, `??`).
        lazy: bool,
    },
}

/// Highlight classification for a sub-slice produced by intersecting syntax spans with active find matches.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum CodeFindMatchHighlight {
    /// Slice does not overlap any search match.
    #[default]
    None,
    /// Slice overlaps a non-active search match (`editor.findMatchHighlightBackground`).
    Other,
    /// Slice overlaps the currently selected active match (`editor.findMatchBackground`).
    Current,
    /// Caller-supplied custom highlight background color.
    Custom(Color),
}
