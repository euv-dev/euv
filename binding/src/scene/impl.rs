use super::*;

/// Implements reactive scope attachment and traversal on pure imperative `SceneTree`.
impl ReactiveSceneExt for SceneTree {
    /// Attaches `scope` to `id` so node disposal automatically disposes `scope`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree reference.
    /// - `NodeId` - Target scene node handle.
    /// - `Scope` - Reactive ownership scope.
    fn attach_scope(&mut self, id: NodeId, scope: Scope) {
        ReactiveBridge::ensure_installed();
        let tag: u64 = scope.id().to_raw_u64();
        if self.owner_tag(id).is_none() {
            self.set_owner_tag(id, Some(tag));
        } else {
            self.attach_cleanup(id, move || {
                scope.dispose();
            });
        }
    }

    /// Returns `true` when `id` carries an attached reactive scope owner tag.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Target scene node handle.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `id` owns a reactive scope.
    fn has_scope(&self, id: NodeId) -> bool {
        self.owner_tag(id).is_some()
    }

    /// Collects all reactive `ScopeId` values attached to live nodes in the subtree rooted at `root`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Root node handle.
    ///
    /// # Returns
    ///
    /// - `Vec<ScopeId>` - Collected reactive scope identifiers.
    fn collect_subtree_scope_ids(&self, root: NodeId) -> Vec<ScopeId> {
        ReactiveBridge::ensure_installed();
        self.collect_subtree_owner_tags(root)
            .into_iter()
            .map(ScopeId::from_raw_u64)
            .collect()
    }
}

/// Implements reactive text and style effect bindings on pure imperative `SceneHandle`.
impl ReactiveSceneHandleExt for SceneHandle {
    /// Binds a reactive string producer to `node_id` via an `Effect`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target text node handle.
    /// - `CallbackFn` - Reactive text producer closure.
    ///
    /// # Returns
    ///
    /// - `Effect` - Registered reactive effect.
    fn bind_text<CallbackFn>(&self, node_id: NodeId, mut producer: CallbackFn) -> Effect
    where
        CallbackFn: FnMut() -> String + 'static,
    {
        ReactiveBridge::ensure_installed();
        let handle: Self = self.clone();
        Effect::new(move || {
            let value: String = producer();
            handle.mutate(move |tree: &mut SceneTree| {
                tree.set_text(node_id, value);
            });
        })
    }

    /// Binds a zero-allocation reactive text writer reusing one persistent `String` scratch buffer on `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target text node handle.
    /// - `CallbackFn` - Writer closure populating the reused `&mut String`.
    ///
    /// # Returns
    ///
    /// - `Effect` - Registered reactive effect.
    fn bind_text_into<CallbackFn>(&self, node_id: NodeId, mut writer: CallbackFn) -> Effect
    where
        CallbackFn: FnMut(&mut String) + 'static,
    {
        ReactiveBridge::ensure_installed();
        let handle: Self = self.clone();
        let mut scratch: String = String::new();
        Effect::new(move || {
            scratch.clear();
            writer(&mut scratch);
            let text_slice: &str = scratch.as_str();
            let mut applied: bool = false;
            handle.with_write(
                |tree: &mut SceneTree| {
                    tree.set_text_str(node_id, text_slice);
                    applied = true;
                },
                (),
            );
            if !applied {
                let owned: String = scratch.clone();
                handle.mutate(move |tree: &mut SceneTree| {
                    tree.set_text(node_id, owned);
                });
            }
        })
    }

    /// Binds a reactive `Style` producer to `node_id` via an `Effect`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target scene node handle.
    /// - `CallbackFn` - Reactive style producer closure.
    ///
    /// # Returns
    ///
    /// - `Effect` - Registered reactive effect.
    fn bind_style<CallbackFn>(&self, node_id: NodeId, mut producer: CallbackFn) -> Effect
    where
        CallbackFn: FnMut() -> Style + 'static,
    {
        ReactiveBridge::ensure_installed();
        let handle: Self = self.clone();
        Effect::new(move || {
            let style: Style = producer();
            handle.mutate(move |tree: &mut SceneTree| {
                tree.set_style(node_id, style);
            });
        })
    }
}
