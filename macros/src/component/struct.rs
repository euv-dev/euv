use super::*;

/// Parsed arguments passed to `#[component(...)]` (e.g. `#[component(retention = Freeze)]` or `#[component(lifecycle)]`).
pub(crate) struct ComponentAttrArgs {
    /// Whether the component implements `::euv::Lifecycle` manually instead of generating a default `impl Lifecycle`.
    pub(crate) lifecycle: bool,
    /// Optional `PageRetention` variant identifier (`Destroy`, `Freeze`, or `Alive`).
    pub(crate) retention: Option<Ident>,
}
