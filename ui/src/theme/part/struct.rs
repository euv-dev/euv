use super::*;

/// Lightweight zero-allocation-when-empty map of per-sub-part `Style` overrides attached to any `euv-ui` component.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub struct EuvPartStyles {
    /// Ordered `(part, style)` override entries where later updates merge onto existing entries for the same part.
    pub(crate) entries: Vec<(EuvUiPart, Style)>,
}
