use super::*;

pub(super) struct ShowcaseSurface {
    pub(super) inner: HeadlessPlatform,
    pub(super) attempts: Rc<Cell<u32>>,
    pub(super) failures: Vec<u32>,
    pub(super) close_after: u32,
    pub(super) fault: PlatformError,
    pub(super) bridge_probe: Option<String>,
    pub(super) foreground_on_wait: bool,
    pub(super) freeze_after_first_loss: Option<Rc<Cell<bool>>>,
    pub(super) command_fault: Option<PlatformError>,
}

pub(super) struct ScratchCaptureDir {
    pub(super) path: PathBuf,
}
