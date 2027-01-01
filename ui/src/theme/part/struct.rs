use super::*;

/// Lightweight zero-allocation-when-empty map of per-sub-part `Style` overrides attached to any `euv-ui` component.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub struct EuvPartStyles {
    /// Ordered `(part, style)` override entries where later updates merge onto existing entries for the same part.
    pub(crate) entries: Vec<(EuvUiPart, Style)>,
    /// Compact 64-bit presence bitmask (`bits 0..59` for built-in variants, bit `63` for `EuvUiPart::Custom`) enabling O(1) miss short-circuits.
    #[get(type(copy))]
    pub(crate) mask: u64,
}
