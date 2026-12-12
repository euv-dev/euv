use super::*;

/// Lexer token emitted by the tolerant HTML5 preview tokenizer.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum HtmlToken {
    /// Opening or self-closing tag with lowercase tag name and decoded attributes.
    StartTag {
        /// Lowercase HTML tag name.
        name: String,
        /// Attribute `(name, value)` pairs with lowercase keys.
        attrs: Vec<(String, String)>,
        /// Whether the tag ended with `/>`.
        self_closing: bool,
    },
    /// Closing tag with lowercase tag name.
    EndTag(String),
    /// Decoded text run between tags.
    Text(String),
}

/// Tree node stored inside a parsed `HtmlDocument`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum HtmlNode {
    /// Plain decoded text node.
    Text(String),
    /// Structured HTML element with attributes and children.
    Element(HtmlElement),
}

/// Subset of CSS `display` values supported by the native HTML preview layout engine.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum HtmlDisplay {
    /// Flex container layout.
    Flex,
    /// Block container layout.
    Block,
    /// Inline flow element.
    Inline,
    /// Hidden element skipped from the rendered scene tree.
    None,
}

/// Flattened inline segment produced when rendering mixed rich inline HTML runs.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum HtmlInlineSegment {
    /// Styled plain text run.
    Text {
        /// Text content after whitespace normalization.
        text: String,
        /// Inherited and overridden inline text styling.
        style: HtmlInlineTextStyle,
    },
    /// Inline `<code>` badge run.
    Code {
        /// Monospace code content.
        text: String,
        /// Inherited inline text styling.
        style: HtmlInlineTextStyle,
    },
    /// Inline `<kbd>` tactile keycap badge run.
    Kbd {
        /// Keyboard shortcut or key label.
        text: String,
        /// Inherited inline text styling.
        style: HtmlInlineTextStyle,
    },
    /// Inline `<a>` hyperlink run.
    Link {
        /// Visible anchor label.
        text: String,
        /// Target URL attribute value.
        href: String,
        /// Styled link typography.
        style: HtmlInlineTextStyle,
    },
    /// Inline pill badge for void or interactive elements (`<img>`, `<button>`, `<input>`).
    Badge {
        /// Human-readable label shown inside the badge.
        label: String,
        /// Whether this badge renders as a primary button accent.
        accent: bool,
        /// Inherited inline text styling.
        style: HtmlInlineTextStyle,
    },
    /// Explicit `<br>` line break splitting inline flow onto a new row.
    LineBreak,
}
