use super::*;

/// Reactive ownership scope extension methods on pure imperative `SceneTree`.
pub trait ReactiveSceneExt {
    /// Attaches a reactive `Scope` to scene node `id` so disposing `id` automatically disposes `scope`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree reference.
    /// - `NodeId` - Target scene node handle.
    /// - `Scope` - Reactive scope bound to the node's lifetime.
    fn attach_scope(&mut self, id: NodeId, scope: Scope);

    /// Returns `true` when scene node `id` owns an attached reactive scope.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Target scene node handle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `id` has a reactive owner scope attached.
    #[must_use]
    fn has_scope(&self, id: NodeId) -> bool;

    /// Collects all reactive `ScopeId` values owned by nodes within the subtree rooted at `root`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Root node handle of the traversal.
    ///
    /// # Returns
    ///
    /// - `Vec<ScopeId>` - Collected reactive scope identifiers in pre-order.
    #[must_use]
    fn collect_subtree_scope_ids(&self, root: NodeId) -> Vec<ScopeId>;
}

/// Reactive text and style binding extension methods on pure imperative `SceneHandle`.
pub trait ReactiveSceneHandleExt {
    /// Binds a reactive text producer closure to `node_id` via a surgical `Effect`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target text node handle.
    /// - `CallbackFn` - Reactive string producer closure.
    ///
    /// # Returns
    ///
    /// - `Effect` - Registered reactive effect updating `node_id` in place.
    fn bind_text<CallbackFn>(&self, node_id: NodeId, producer: CallbackFn) -> Effect
    where
        CallbackFn: FnMut() -> String + 'static;

    /// Binds a zero-allocation reactive text writer closure reusing one persistent `String` scratch buffer on `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target text node handle.
    /// - `CallbackFn` - Writer closure formatting updated text into the provided `&mut String`.
    ///
    /// # Returns
    ///
    /// - `Effect` - Registered reactive effect updating `node_id` in place.
    fn bind_text_into<CallbackFn>(&self, node_id: NodeId, writer: CallbackFn) -> Effect
    where
        CallbackFn: FnMut(&mut String) + 'static;

    /// Binds a reactive `Style` producer closure to `node_id` via a surgical `Effect`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target scene node handle.
    /// - `CallbackFn` - Reactive style producer closure.
    ///
    /// # Returns
    ///
    /// - `Effect` - Registered reactive effect updating `node_id` in place.
    fn bind_style<CallbackFn>(&self, node_id: NodeId, producer: CallbackFn) -> Effect
    where
        CallbackFn: FnMut() -> Style + 'static;
}
