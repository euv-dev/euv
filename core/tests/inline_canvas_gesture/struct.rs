use super::*;

pub(super) struct InlineCanvasHarness {
    pub(super) app: App,
    pub(super) canvas_id: NodeId,
    pub(super) scroll_id: NodeId,
    pub(super) downs: Rc<Cell<u32>>,
    pub(super) moves: Rc<Cell<u32>>,
    pub(super) cancels: Rc<Cell<u32>>,
}
