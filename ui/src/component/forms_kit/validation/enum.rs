use super::*;

/// Composable declarative validation constraint evaluated against string field values.
#[derive(Clone)]
pub enum EuvValidationRule {
    /// Rejects empty or whitespace-only input.
    Required,
    /// Requires at least the specified Unicode scalar character count.
    MinLen(usize),
    /// Rejects input exceeding the specified Unicode scalar character count.
    MaxLen(usize),
    /// Requires numeric input parsing as `f64` greater than or equal to the bound.
    MinVal(f64),
    /// Requires numeric input parsing as `f64` less than or equal to the bound.
    MaxVal(f64),
    /// Requires a syntactically valid email address (`local@domain.tld`).
    Email,
    /// Requires a syntactically valid `http://` or `https://` URL.
    Url,
    /// Requires prefix, substring, and suffix matching with a custom failure message.
    Pattern {
        /// Optional required prefix (`""` skips prefix matching).
        prefix: String,
        /// Optional required substring (`""` skips substring matching).
        contains: String,
        /// Optional required suffix (`""` skips suffix matching).
        suffix: String,
        /// Error message surfaced when matching fails (`""` uses default message).
        message: String,
    },
    /// Invokes a caller-supplied validation closure.
    Custom(EuvValidationPredicate),
}

/// Lifecycle validation status of a single form field.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum EuvValidationState {
    /// Field has not yet been validated or errors were cleared.
    #[default]
    Idle,
    /// Field satisfied every registered validation rule.
    Valid,
    /// Field has a non-blocking advisory warning caption.
    Warning(String),
    /// Field failed validation with a blocking error caption.
    Error(String),
}
