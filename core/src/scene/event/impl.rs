use super::*;

/// Default-action suppression controls for `Event`.
impl Event {
    /// Marks this event as handled so built-in framework actions such as default input text paste are skipped.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Dispatched event envelope.
    pub fn prevent_default(&self) {
        let Self {
            default_prevented, ..
        } = self;
        default_prevented.set(true);
    }

    /// Returns `true` when an event handler called `prevent_default()` on this event.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Dispatched event envelope.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether default framework handling has been suppressed.
    #[must_use]
    pub fn is_default_prevented(&self) -> bool {
        let Self {
            default_prevented, ..
        } = self;
        default_prevented.get()
    }
}

/// Safe handler lookup for `EventHandlers`.
impl EventHandlers {
    /// Constructs an empty `EventHandlers` table in `const` contexts without heap allocation.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty event handler collection with all callback slots set to `None`.
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            on_click: None,
            on_context_menu: None,
            on_pointer_down: None,
            on_pointer_move: None,
            on_pointer_up: None,
            on_pointer_cancel: None,
            on_pointer_enter: None,
            on_pointer_leave: None,
            on_scroll: None,
            on_key_down: None,
            on_change: None,
            on_focus: None,
            on_blur: None,
        }
    }

    /// Returns `true` when zero event callbacks are registered in this collection.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Event handler collection.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether every handler slot is `None`.
    #[must_use]
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        let Self {
            on_click,
            on_context_menu,
            on_pointer_down,
            on_pointer_move,
            on_pointer_up,
            on_pointer_cancel,
            on_pointer_enter,
            on_pointer_leave,
            on_scroll,
            on_key_down,
            on_change,
            on_focus,
            on_blur,
        } = self;
        on_click.is_none()
            && on_context_menu.is_none()
            && on_pointer_down.is_none()
            && on_pointer_move.is_none()
            && on_pointer_up.is_none()
            && on_pointer_cancel.is_none()
            && on_pointer_enter.is_none()
            && on_pointer_leave.is_none()
            && on_scroll.is_none()
            && on_key_down.is_none()
            && on_change.is_none()
            && on_focus.is_none()
            && on_blur.is_none()
    }

    /// Clones the registered handler matching `kind`, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Event handler collection.
    /// - `&EventKind` - Event kind being dispatched.
    ///
    /// # Returns
    ///
    /// - `Option<EventHandler>` - Matching callback handle.
    #[must_use]
    pub fn handler_for(&self, kind: &EventKind) -> Option<EventHandler> {
        let Self {
            on_click,
            on_context_menu,
            on_pointer_down,
            on_pointer_move,
            on_pointer_up,
            on_pointer_cancel,
            on_pointer_enter,
            on_pointer_leave,
            on_scroll,
            on_key_down,
            on_change,
            on_focus,
            on_blur,
        } = self;
        match kind {
            EventKind::Click(_) => on_click.clone(),
            EventKind::ContextMenu(_) => on_context_menu.clone(),
            EventKind::PointerDown(_) => on_pointer_down.clone(),
            EventKind::PointerMove(_) => on_pointer_move.clone(),
            EventKind::PointerUp(_) => on_pointer_up.clone(),
            EventKind::PointerCancel => on_pointer_cancel.clone(),
            EventKind::PointerEnter => on_pointer_enter.clone(),
            EventKind::PointerLeave => on_pointer_leave.clone(),
            EventKind::Scroll(_) => on_scroll.clone(),
            EventKind::KeyDown(_, _) => on_key_down.clone(),
            EventKind::KeyUp(_, _) | EventKind::TextInput(_) => None,
            EventKind::Change(_) => on_change.clone(),
            EventKind::Focus => on_focus.clone(),
            EventKind::Blur => on_blur.clone(),
        }
    }

    /// Returns `true` when a callback is registered for `kind` without cloning the underlying `Rc`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Event handler collection.
    /// - `&EventKind` - Event kind being queried.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether a matching handler slot is populated.
    #[must_use]
    #[inline(always)]
    pub fn has_handler_for(&self, kind: &EventKind) -> bool {
        let Self {
            on_click,
            on_context_menu,
            on_pointer_down,
            on_pointer_move,
            on_pointer_up,
            on_pointer_cancel,
            on_pointer_enter,
            on_pointer_leave,
            on_scroll,
            on_key_down,
            on_change,
            on_focus,
            on_blur,
        } = self;
        match kind {
            EventKind::Click(_) => on_click.is_some(),
            EventKind::ContextMenu(_) => on_context_menu.is_some(),
            EventKind::PointerDown(_) => on_pointer_down.is_some(),
            EventKind::PointerMove(_) => on_pointer_move.is_some(),
            EventKind::PointerUp(_) => on_pointer_up.is_some(),
            EventKind::PointerCancel => on_pointer_cancel.is_some(),
            EventKind::PointerEnter => on_pointer_enter.is_some(),
            EventKind::PointerLeave => on_pointer_leave.is_some(),
            EventKind::Scroll(_) => on_scroll.is_some(),
            EventKind::KeyDown(_, _) => on_key_down.is_some(),
            EventKind::KeyUp(_, _) | EventKind::TextInput(_) => false,
            EventKind::Change(_) => on_change.is_some(),
            EventKind::Focus => on_focus.is_some(),
            EventKind::Blur => on_blur.is_some(),
        }
    }
}

/// Accessor helper for `ScrollDispatchOutcome`.
impl ScrollDispatchOutcome {
    /// Returns the active scroll container that most recently consumed delta during this dispatch, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Dispatch outcome reference.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Scroll container handle eligible for gesture or smooth-scroll handoff.
    #[must_use]
    pub(crate) fn active_target(&self) -> Option<NodeId> {
        let Self { active_target, .. } = self;
        *active_target
    }
}
