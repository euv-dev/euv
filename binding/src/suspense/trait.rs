use super::*;

/// Reactive scene-tree mounting extension for `SuspenseBoundary`.
pub trait ReactiveSuspenseExt {
    /// Mounts a reactive container that switches automatically between `fallback_builder` and `content_builder`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Suspense boundary reference.
    /// - `&mut Context` - Active scene build context.
    /// - `Style` - Host container style.
    /// - `FallbackFn` - Builder invoked while pending with no ready data.
    /// - `ContentFn` - Builder invoked when ready or revalidating (second argument is `is_revalidating`).
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted host container node handle.
    #[must_use]
    fn mount<FallbackFn, ContentFn>(
        &self,
        ctx: &mut Context,
        container_style: Style,
        fallback_builder: FallbackFn,
        content_builder: ContentFn,
    ) -> NodeId
    where
        FallbackFn: Fn(&mut Context) -> NodeId + 'static,
        ContentFn: Fn(&mut Context, bool) -> NodeId + 'static;
}
