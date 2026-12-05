/// Zero-dependency RFC 8259 JSON value AST parsed and inspected by `EuvJsonTree`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum JsonNodeValue {
    /// JSON `null`.
    Null,
    /// JSON boolean (`true` or `false`).
    Bool(bool),
    /// Exact numeric lexeme string (preserving precision without floating-point rounding).
    Number(String),
    /// Unescaped UTF-8 string value.
    String(String),
    /// Ordered JSON array.
    Array(Vec<JsonNodeValue>),
    /// Ordered JSON object key-value entries preserving source key order.
    Object(Vec<(String, JsonNodeValue)>),
}

/// Visual type tag assigned to each flattened row inside `EuvJsonTree`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum JsonValueKind {
    /// Object container (`{...}`).
    Object,
    /// Array container (`[...]`).
    Array,
    /// String scalar.
    String,
    /// Numeric scalar.
    Number,
    /// Boolean scalar.
    Bool,
    /// Null scalar.
    #[default]
    Null,
}
