/// Attribute argument key for configuring `PageRetention` in `#[component(retention = Freeze)]`.
pub(crate) const COMP_ATTR_RETENTION: &str = "retention";
/// Attribute argument flag opting into a manual `impl Lifecycle for T` block (`#[component(lifecycle)]`).
pub(crate) const COMP_ATTR_LIFECYCLE: &str = "lifecycle";
/// Error message for unknown `#[component(...)]` argument keys.
pub(crate) const ERR_COMPONENT_UNKNOWN_ATTR: &str = "unknown `#[component]` attribute — expected `lifecycle` or `retention = Destroy | Freeze | Alive`";
/// Error message when `#[component(lifecycle)]` is combined with `retention = ...`.
pub(crate) const ERR_COMPONENT_LIFECYCLE_AND_RETENTION: &str = "`#[component(lifecycle)]` cannot be combined with `retention = ...` — implement `fn retention_policy(&self) -> PageRetention` directly inside `impl Lifecycle`";
/// Error message when `#[component]` is applied to a non-struct item.
pub(crate) const ERR_COMPONENT_EXPECT_STRUCT: &str = "`#[component]` must be applied to a `struct` definition (for example `#[component] pub struct MyView { ... }`), not an `impl` block";
