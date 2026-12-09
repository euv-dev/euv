use super::*;

/// Shared event handler callback stored on a scene node.
pub type EventHandler = Rc<RefCell<dyn FnMut(&Event)>>;

/// Custom 2D canvas draw callback invoked during the paint pass.
pub type CanvasDrawCallback = Rc<RefCell<dyn FnMut(Rect, &mut DisplayList)>>;
