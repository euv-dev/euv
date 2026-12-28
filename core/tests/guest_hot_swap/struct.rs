use super::*;

#[derive(Clone, Debug, Default)]
pub(crate) struct BridgeCallLog {
    pub(crate) unix_ms_calls: usize,
    pub(crate) monotonic_ns_calls: usize,
    pub(crate) random_fill_len: usize,
    pub(crate) logs: Vec<(u32, String)>,
    pub(crate) measured_texts: Vec<String>,
    pub(crate) cursors: Vec<u32>,
    pub(crate) ime_rects: Vec<Rect>,
    pub(crate) window_cmds: Vec<Vec<u8>>,
    pub(crate) wakeups: usize,
    pub(crate) http_starts: Vec<Vec<u8>>,
    pub(crate) http_cancels: Vec<u64>,
    pub(crate) storage_ops: Vec<Vec<u8>>,
    pub(crate) fs_ops: Vec<Vec<u8>>,
    pub(crate) exec_starts: Vec<Vec<u8>>,
    pub(crate) exec_cancels: Vec<u64>,
    pub(crate) audio_ops: Vec<Vec<u8>>,
    pub(crate) clipboard_writes: Vec<String>,
    pub(crate) clipboard_reads: usize,
    pub(crate) opened_urls: Vec<String>,
    pub(crate) notifications: Vec<Vec<u8>>,
    pub(crate) haptics: Vec<u32>,
    pub(crate) registered_images: Vec<(u32, u32, usize)>,
    pub(crate) released_images: Vec<u64>,
}

#[derive(Clone, Debug)]
pub(crate) struct RecordingGuestHostBridge {
    pub(crate) log: Arc<Mutex<BridgeCallLog>>,
    pub(crate) images: HashMap<u64, ImageBuffer>,
    pub(crate) next_id: u64,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct MinimalDefaultBridge;

#[derive(Clone, Debug)]
pub(crate) struct WasmGuestSpec {
    pub(crate) abi_version: u32,
    pub(crate) omit_render_export: bool,
    pub(crate) init_code: u32,
    pub(crate) restore_code: u32,
    pub(crate) snapshot_code: u32,
    pub(crate) render_status: u32,
    pub(crate) tick_outcome_packed: u64,
    pub(crate) render_wire: Vec<u8>,
    pub(crate) snapshot_wire: Vec<u8>,
    pub(crate) trap_in_init: bool,
    pub(crate) trap_in_event: bool,
    pub(crate) trap_in_tick: bool,
    pub(crate) trap_in_render: bool,
    pub(crate) trap_in_restore: bool,
    pub(crate) trap_in_snapshot: bool,
    pub(crate) loop_in_tick: bool,
    pub(crate) loop_in_render: bool,
    pub(crate) exercise_host_imports: bool,
    pub(crate) exercise_invalid_host_imports: bool,
    pub(crate) render_out_oob: bool,
    pub(crate) extra_padding: usize,
}

pub(crate) struct RealMountedAppGuest {
    pub(crate) app: App,
    pub(crate) wid: WindowId,
    pub(crate) route: Rc<RefCell<String>>,
    pub(crate) clicks: Rc<Cell<u32>>,
    pub(crate) route_text_id: NodeId,
    pub(crate) count_text_id: NodeId,
    pub(crate) dirty: bool,
}

#[derive(Default)]
pub(crate) struct ReentrantMeasureGuest {
    pub(crate) measured_calls: u32,
}
