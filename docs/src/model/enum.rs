use super::*;

/// Structured content block extracted from a Markdown documentation file.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub enum DocBlock {
    /// Section heading with level (1..=6), anchor slug, and text.
    Heading {
        /// Heading depth from 1 to 6.
        level: u8,
        /// URL anchor slug.
        slug: String,
        /// Visible heading text.
        text: String,
    },
    /// Plain paragraph text.
    Paragraph(String),
    /// Fenced or indented code block with optional language tag.
    Code {
        /// Language identifier (for example `rust` or `shell`).
        language: String,
        /// Source code text.
        code: String,
    },
    /// Unordered or ordered list item text.
    ListItem(String),
    /// Blockquote or callout note paragraph text.
    BlockQuote(String),
    /// GitHub-Flavored Markdown table with header cells and body rows.
    Table {
        /// Column header labels.
        headers: Vec<String>,
        /// Table body rows aligned with `headers`.
        rows: Vec<Vec<String>>,
    },
    /// Embedded image with alt text and source URL.
    Image {
        /// Image alternative text description.
        alt: String,
        /// Image source URL or relative asset path.
        src: String,
    },
    /// Thematic horizontal section divider (`---`).
    HorizontalRule,
}

/// Flexible YAML/JSON scalar value coerced to string during frontmatter deserialization.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(untagged)]
pub(crate) enum FrontmatterScalar {
    /// UTF-8 string value.
    String(String),
    /// Signed integer scalar.
    Int(i64),
    /// Unsigned integer scalar.
    Uint(u64),
    /// Floating-point scalar.
    Float(f64),
    /// Boolean scalar.
    Bool(bool),
}

/// Flexible scalar-or-sequence frontmatter list (used for `category:`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(untagged)]
pub(crate) enum FrontmatterScalarOrSeq {
    /// Single scalar value normalized into a one-element list.
    Single(FrontmatterScalar),
    /// Sequence of optional scalar values.
    Seq(Vec<Option<FrontmatterScalar>>),
}
