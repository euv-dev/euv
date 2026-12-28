use super::*;

/// Target storage that receives a created `NodeId` via `view!` `node_ref:`.
pub trait NodeRefTarget {
    /// Stores the mounted `NodeId` handle into this reference target.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference target.
    /// - `NodeId` - Newly created scene node handle.
    fn bind_node_ref(&mut self, id: NodeId);
}

/// Imperative text payload trait mounted into a scene node without requiring a reactive runtime.
pub trait TextNodeContent {
    /// Mounts this static text payload into `ctx` with `style`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Static text value.
    /// - `&mut Context` - Active scene build context.
    /// - `Style` - Resolved text style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted text scene node handle.
    fn mount_text_content(self, ctx: &mut Context, style: Style) -> NodeId;

    /// Mounts this static text payload into the ambient `Context` without cloning `Context`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Static text value.
    /// - `Style` - Resolved text style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted text scene node handle.
    fn mount_text_current(self, style: Style) -> NodeId;
}
