use super::*;

/// Dispatched UI event envelope carrying target node, event payload, and default-action suppression state.
#[derive(Clone, Data, Debug, New, PartialEq)]
pub struct Event {
    /// Scene node receiving this event.
    #[get(type(copy))]
    pub(crate) target: NodeId,
    /// Specific event variant and payload.
    pub(crate) kind: EventKind,
    /// Whether an event handler suppressed built-in framework handling via `prevent_default()`.
    #[new(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) default_prevented: Cell<bool>,
}

/// Attached event listener slots on a `SceneNode`.
#[derive(Clone, CustomDebug, Data, Default)]
pub struct EventHandlers {
    /// Click / tap callback.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) on_click: Option<EventHandler>,
    /// Secondary right-click / context menu callback.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) on_context_menu: Option<EventHandler>,
    /// Pointer down callback.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) on_pointer_down: Option<EventHandler>,
    /// Pointer move callback.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) on_pointer_move: Option<EventHandler>,
    /// Pointer up callback.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) on_pointer_up: Option<EventHandler>,
    /// Pointer cancel callback invoked when OS or gesture arbitration aborts an active press.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) on_pointer_cancel: Option<EventHandler>,
    /// Pointer enter callback.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) on_pointer_enter: Option<EventHandler>,
    /// Pointer leave callback.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) on_pointer_leave: Option<EventHandler>,
    /// Scroll callback.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) on_scroll: Option<EventHandler>,
    /// Key down callback.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) on_key_down: Option<EventHandler>,
    /// Text change callback for input widgets.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) on_change: Option<EventHandler>,
    /// Focus gained callback.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) on_focus: Option<EventHandler>,
    /// Focus lost callback.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) on_blur: Option<EventHandler>,
}

/// Normalized scroll bounds and current offsets for a single scene node across standard and virtualized scroll views.
#[derive(Clone, Copy, Debug, Default, Getter, New, PartialEq)]
pub(crate) struct ScrollAxisMetrics {
    /// Whether the node is an `Overflow::Scroll` container.
    #[get(type(copy))]
    pub(crate) is_scroll_box: bool,
    /// Whether the node carries virtualized vertical scroll metrics.
    #[get(type(copy))]
    pub(crate) is_virtual: bool,
    /// Current clamped horizontal scroll offset in logical pixels.
    #[get(type(copy))]
    pub(crate) cur_x: f32,
    /// Maximum horizontal scroll extent in logical pixels.
    #[get(type(copy))]
    pub(crate) max_x: f32,
    /// Current clamped vertical scroll offset in logical pixels.
    #[get(type(copy))]
    pub(crate) cur_y: f32,
    /// Maximum vertical scroll extent in logical pixels.
    #[get(type(copy))]
    pub(crate) max_y: f32,
    /// Full virtualized content height in logical pixels when `is_virtual` is `true`.
    #[get(type(copy))]
    pub(crate) total_virtual_h: f32,
}

/// Result of dispatching a scroll delta across an ancestor scroll chain.
#[derive(Clone, Copy, Debug, Default, Getter, New, PartialEq)]
pub(crate) struct ScrollDispatchOutcome {
    /// Whether any container in the chain consumed non-zero scroll delta.
    #[get(type(copy))]
    pub(crate) moved: bool,
    /// Outermost container that most recently consumed delta during chaining for gesture/smooth-scroll handoff.
    #[get(skip)]
    pub(crate) active_target: Option<NodeId>,
}

/// Pre-layout scroll anchoring snapshot preserving a scrolled container's visual anchor across dynamic content height changes.
#[derive(Clone, Copy, Debug, Default, Getter, New, PartialEq)]
pub(crate) struct ScrollAnchorSnapshot {
    /// Scrolled `Overflow::Scroll` container node handle.
    #[get(type(copy))]
    pub(crate) scroll_id: NodeId,
    /// Stable visible descendant anchor node near the top of `scroll_id`'s viewport.
    #[get(type(copy))]
    pub(crate) anchor_id: NodeId,
    /// Anchor node's pre-layout logical top Y offset relative to `scroll_id`'s content top.
    #[get(type(copy))]
    pub(crate) old_anchor_rel_y: f32,
}
