use super::*;

pub(super) struct FreezeProbeGameScene {
    pub(super) ticks: Rc<Cell<u32>>,
    pub(super) renders: Rc<Cell<u32>>,
}

pub(super) struct SubtreePageProbe {
    pub(super) label: &'static str,
    pub(super) log: Rc<RefCell<Vec<String>>>,
}
