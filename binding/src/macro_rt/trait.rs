use super::*;

/// Unified static and reactive text-node mounting trait used by `view!` macro expansions.
pub trait ReactiveTextContent {
    /// Mounts this static or reactive text value into `ctx` using `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Text value or reactive closure.
    /// - `&mut Context` - Active scene build context.
    /// - `Style` - Resolved text style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted text node handle.
    #[must_use]
    fn mount_text_content(self, ctx: &mut Context, style: Style) -> NodeId;

    /// Mounts this static or reactive text value into the ambient `Context` using `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Text value or reactive closure.
    /// - `Style` - Resolved text style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted text node handle.
    #[must_use]
    fn mount_text_current(self, style: Style) -> NodeId;
}
