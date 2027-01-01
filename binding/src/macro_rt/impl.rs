use super::*;

/// Static associated reactive macro runtime helpers on `ReactiveBinding`.
impl ReactiveBinding {
    /// Mounts a reactive text node in the ambient `Context` bound to `producer`.
    ///
    /// # Arguments
    ///
    /// - `Style` - Resolved text style.
    /// - `CallbackFn` - Reactive text producer closure returning any `Into<String>`.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted reactive text node handle.
    #[must_use]
    pub fn mount_reactive_text<CallbackFn, TextValue>(
        style: Style,
        mut producer: CallbackFn,
    ) -> NodeId
    where
        CallbackFn: FnMut() -> TextValue + 'static,
        TextValue: Into<String>,
    {
        ReactiveBridge::ensure_installed();
        Context::with_current(|ctx: &Context| {
            let mut owned: Context = ctx.clone();
            owned.reactive_text(style, move || producer().into())
        })
    }

    /// Binds a reactive `Style` closure to `node_id` using the ambient `Context`.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Target scene node handle.
    /// - `CallbackFn` - Reactive style producer closure.
    pub fn bind_style_current<CallbackFn>(node_id: NodeId, producer: CallbackFn)
    where
        CallbackFn: FnMut() -> Style + 'static,
    {
        ReactiveBridge::ensure_installed();
        Context::with_current(|ctx: &Context| {
            let mut owned: Context = ctx.clone();
            owned.bind_style(node_id, producer);
        });
    }

    /// Binds a reactive children closure to `host` using the ambient `Context`.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Host container node handle.
    /// - `CallbackFn` - Reactive zero-argument child builder closure.
    pub fn bind_children_current<CallbackFn>(host: NodeId, builder: CallbackFn)
    where
        CallbackFn: FnMut() -> Vec<NodeId> + 'static,
    {
        ReactiveBridge::ensure_installed();
        Context::with_current(|ctx: &Context| {
            let mut owned: Context = ctx.clone();
            owned.bind_children(host, builder);
        });
    }
}

/// Static owned `String` text mounting for `view!`.
impl ReactiveTextContent for String {
    /// Mounts a static text scene node from this `String`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Owned text string.
    /// - `&mut Context` - Active scene build context.
    /// - `Style` - Resolved text style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted text node handle.
    fn mount_text_content(self, ctx: &mut Context, style: Style) -> NodeId {
        ctx.text(self, style)
    }

    /// Mounts a static text scene node from this `String` in the ambient `Context`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Owned text string.
    /// - `Style` - Resolved text style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted text node handle.
    fn mount_text_current(self, style: Style) -> NodeId {
        NodeInitPatch::mount_text_owned(self, style)
    }
}

/// Static `&str` text mounting for `view!`.
impl ReactiveTextContent for &str {
    /// Mounts a static text scene node from this `&str`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Borrowed string slice.
    /// - `&mut Context` - Active scene build context.
    /// - `Style` - Resolved text style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted text node handle.
    fn mount_text_content(self, ctx: &mut Context, style: Style) -> NodeId {
        ctx.text(self.to_string(), style)
    }

    /// Mounts a static text scene node from this `&str` in the ambient `Context`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Borrowed string slice.
    /// - `Style` - Resolved text style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted text node handle.
    fn mount_text_current(self, style: Style) -> NodeId {
        NodeInitPatch::mount_text_str(self, style)
    }
}

/// Static `&String` text mounting for `view!`.
impl ReactiveTextContent for &String {
    /// Mounts a static text scene node from this `&String`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Borrowed string reference.
    /// - `&mut Context` - Active scene build context.
    /// - `Style` - Resolved text style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted text node handle.
    fn mount_text_content(self, ctx: &mut Context, style: Style) -> NodeId {
        ctx.text(self.clone(), style)
    }

    /// Mounts a static text scene node from this `&String` in the ambient `Context`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Borrowed string reference.
    /// - `Style` - Resolved text style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted text node handle.
    fn mount_text_current(self, style: Style) -> NodeId {
        NodeInitPatch::mount_text_str(self.as_str(), style)
    }
}

/// Static `Cow<str>` text mounting for `view!`.
impl ReactiveTextContent for Cow<'_, str> {
    /// Mounts a static text scene node from this `Cow<str>`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Copy-on-write text value.
    /// - `&mut Context` - Active scene build context.
    /// - `Style` - Resolved text style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted text node handle.
    fn mount_text_content(self, ctx: &mut Context, style: Style) -> NodeId {
        ctx.text(self.into_owned(), style)
    }

    /// Mounts a static text scene node from this `Cow<str>` in the ambient `Context`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Copy-on-write text value.
    /// - `Style` - Resolved text style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted text node handle.
    fn mount_text_current(self, style: Style) -> NodeId {
        match self {
            Cow::Owned(owned) => NodeInitPatch::mount_text_owned(owned, style),
            Cow::Borrowed(borrowed) => NodeInitPatch::mount_text_str(borrowed, style),
        }
    }
}

/// Reactive closure text mounting for `view!`.
impl<CallbackFn, TextValue> ReactiveTextContent for CallbackFn
where
    CallbackFn: FnMut() -> TextValue + 'static,
    TextValue: Into<String>,
{
    /// Mounts a reactive text scene node bound to this closure or function item.
    ///
    /// # Arguments
    ///
    /// - `Self` - Reactive text producer closure.
    /// - `&mut Context` - Active scene build context.
    /// - `Style` - Resolved text style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted reactive text node handle.
    fn mount_text_content(mut self, ctx: &mut Context, style: Style) -> NodeId {
        ReactiveBridge::ensure_installed();
        ctx.reactive_text(style, move || self().into())
    }

    /// Mounts a reactive text scene node bound to this closure in the ambient `Context`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Reactive text producer closure.
    /// - `Style` - Resolved text style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted reactive text node handle.
    fn mount_text_current(self, style: Style) -> NodeId {
        ReactiveBinding::mount_reactive_text(style, self)
    }
}
