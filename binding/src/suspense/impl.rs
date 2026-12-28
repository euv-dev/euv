use super::*;

/// Implements reactive scene mounting on `SuspenseBoundary`.
impl ReactiveSuspenseExt for SuspenseBoundary {
    /// Mounts a container switching cleanly across `Pending`, `Revalidating`, and `Ready` states.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Suspense boundary reference.
    /// - `&mut Context` - Active scene build context.
    /// - `Style` - Host container style.
    /// - `FallbackFn` - Builder invoked while pending.
    /// - `ContentFn` - Builder invoked when ready or revalidating.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted host container node handle.
    fn mount<FallbackFn, ContentFn>(
        &self,
        ctx: &mut Context,
        container_style: Style,
        fallback_builder: FallbackFn,
        content_builder: ContentFn,
    ) -> NodeId
    where
        FallbackFn: Fn(&mut Context) -> NodeId + 'static,
        ContentFn: Fn(&mut Context, bool) -> NodeId + 'static,
    {
        ReactiveBridge::ensure_installed();
        let boundary: Self = *self;
        let host: NodeId = ctx.view(container_style);
        ctx.bind_children(host, move || {
            let mut inner_ctx: Context = Context::current();
            match boundary.view_state() {
                SuspenseViewState::Pending => vec![fallback_builder(&mut inner_ctx)],
                SuspenseViewState::Revalidating => vec![content_builder(&mut inner_ctx, true)],
                SuspenseViewState::Ready => vec![content_builder(&mut inner_ctx, false)],
            }
        });
        host
    }
}
